use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use chacha20poly1305::{ChaCha20Poly1305, KeyInit, aead::Aead};
use ed25519_dalek::{Signature, Signer, VerifyingKey};
use hap_crypto::HapPairSetupSrpServer;
use hap_tlv8::{Tlv8Reader, Tlv8Writer};
use hkdf::Hkdf;
use sha2::Sha512;
use tokio::sync::{Mutex, OwnedSemaphorePermit, Semaphore};
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::Zeroizing;

use super::{
    store::{Peer, Store, StoreError, valid_id},
    wire::Response,
};
use crate::private;

const METHOD: u8 = 0;
const ID: u8 = 1;
const SALT: u8 = 2;
const PUBLIC: u8 = 3;
const PROOF: u8 = 4;
const ENCRYPTED: u8 = 5;
const STATE: u8 = 6;
const ERROR: u8 = 7;
const SIGNATURE: u8 = 10;
const PERMISSIONS: u8 = 11;
const FLAGS: u8 = 19;

#[derive(Clone, Copy)]
struct Failure(u8);
const UNKNOWN: Failure = Failure(1);
const AUTH: Failure = Failure(2);
const MAX_PEERS: Failure = Failure(4);
const UNAVAILABLE: Failure = Failure(6);
const BUSY: Failure = Failure(7);

type Fields = Vec<(u8, Vec<u8>)>;

pub(super) struct Pairing {
    store: Arc<Store>,
    code: Arc<Zeroizing<String>>,
    slot: Arc<Semaphore>,
    attempts: Mutex<(Instant, u8)>,
}

#[derive(Default)]
pub(super) struct Handshake {
    setup: Option<(OwnedSemaphorePermit, Setup)>,
    verify: Option<Verify>,
}

enum Setup {
    Proof(Box<HapPairSetupSrpServer>),
    Exchange(Zeroizing<Vec<u8>>),
}
struct Verify {
    shared: Zeroizing<[u8; 32]>,
    key: Zeroizing<[u8; 32]>,
    client: [u8; 32],
    server: [u8; 32],
}
pub(super) struct Secure {
    pub(super) id: String,
    pub(super) peer_key: [u8; 32],
    pub(super) read_key: Zeroizing<[u8; 32]>,
    pub(super) write_key: Zeroizing<[u8; 32]>,
}

impl Pairing {
    pub(super) fn new(store: Arc<Store>, code: Zeroizing<String>) -> Self {
        Self {
            store,
            code: Arc::new(code),
            slot: Arc::new(Semaphore::new(1)),
            attempts: Mutex::new((Instant::now(), 0)),
        }
    }

    pub(super) fn setup_qr(&self) -> std::io::Result<Vec<u8>> {
        super::setup_qr::png(&self.code, &self.store.setup_id)
    }

    pub(super) async fn setup(&self, handshake: &mut Handshake, body: &[u8]) -> Response {
        let Ok(fields) = fields(body) else {
            tracing::debug!("HAP setup request could not be decoded");
            return failure(2, UNKNOWN);
        };
        let state = byte(&fields, STATE).unwrap_or(0);
        let result = self.setup_step(handshake, &fields, state).await;
        let next = match state {
            3 => 4,
            5 => 6,
            _ => 2,
        };
        match result {
            Ok(fields) => {
                if state == 5 {
                    tracing::info!("HAP initial pairing committed");
                }
                Response::tlv(fields)
            }
            Err(error) => {
                tracing::debug!(
                    step = state,
                    hap_code = error.0,
                    "HAP pairing setup rejected"
                );
                handshake.setup = None;
                failure(next, error)
            }
        }
    }

    async fn setup_step(
        &self,
        handshake: &mut Handshake,
        fields: &Fields,
        state: u8,
    ) -> Result<Vec<u8>, Failure> {
        if self.store.paired() {
            return Err(UNAVAILABLE);
        }
        match state {
            1 if handshake.setup.is_none() && handshake.verify.is_none() => {
                if byte(fields, METHOD)? != 0
                    || fields.iter().any(|(tag, value)| {
                        *tag == FLAGS
                            && (value.is_empty()
                                || value.len() > 4
                                || value.iter().any(|byte| *byte != 0))
                    })
                {
                    return Err(UNAVAILABLE);
                }
                let permit = self.slot.clone().try_acquire_owned().map_err(|_| BUSY)?;
                let mut attempts = self.attempts.lock().await;
                if attempts.0.elapsed() >= Duration::from_secs(60) {
                    *attempts = (Instant::now(), 0);
                }
                if attempts.1 >= 5 {
                    return Err(BUSY);
                }
                attempts.1 += 1;
                drop(attempts);
                let code = Arc::clone(&self.code);
                let (srp, salt) =
                    tokio::task::spawn_blocking(move || HapPairSetupSrpServer::new(code.as_str()))
                        .await
                        .map_err(|_| UNKNOWN)?
                        .map_err(|_| UNKNOWN)?;
                let response = tlv(&[(STATE, &[2]), (SALT, &salt), (PUBLIC, &srp.b_pub_bytes())]);
                handshake.setup = Some((permit, Setup::Proof(Box::new(srp))));
                Ok(response)
            }
            3 => {
                let Some((permit, Setup::Proof(srp))) = handshake.setup.take() else {
                    return Err(AUTH);
                };
                let public = get::<384>(fields, PUBLIC)?;
                let proof = get::<64>(fields, PROOF)?;
                let (proof, shared) = tokio::task::spawn_blocking(move || {
                    let proof = srp.verify_m1_prove_m2(&public, &proof).map_err(|_| AUTH)?;
                    let shared = Zeroizing::new(srp.session_key(&public).map_err(|_| AUTH)?);
                    Ok::<_, Failure>((proof, shared))
                })
                .await
                .map_err(|_| UNKNOWN)??;
                handshake.setup = Some((permit, Setup::Exchange(shared)));
                Ok(tlv(&[(STATE, &[4]), (PROOF, &proof)]))
            }
            5 => {
                let Some((_permit, Setup::Exchange(shared))) = handshake.setup.take() else {
                    return Err(AUTH);
                };
                let key = derive(
                    &shared,
                    b"Pair-Setup-Encrypt-Salt",
                    b"Pair-Setup-Encrypt-Info",
                )?;
                let payload = Zeroizing::new(open(&key, b"PS-Msg05", value(fields, ENCRYPTED)?)?);
                let inner = self::fields(&payload)?;
                let controller_id = identifier(&inner)?;
                let peer_key = get::<32>(&inner, PUBLIC)?;
                let controller_x = derive(
                    &shared,
                    b"Pair-Setup-Controller-Sign-Salt",
                    b"Pair-Setup-Controller-Sign-Info",
                )?;
                check_signature(
                    &peer_key,
                    &concat(&[&*controller_x, controller_id.as_bytes(), &peer_key]),
                    &get::<64>(&inner, SIGNATURE)?,
                )?;
                let accessory_x = derive(
                    &shared,
                    b"Pair-Setup-Accessory-Sign-Salt",
                    b"Pair-Setup-Accessory-Sign-Info",
                )?;
                let id = self.store.id.as_bytes();
                let public = self.store.signing.verifying_key().to_bytes();
                let signature = self
                    .store
                    .signing
                    .sign(&concat(&[&*accessory_x, id, &public]))
                    .to_bytes();
                let data = tlv(&[(ID, id), (PUBLIC, &public), (SIGNATURE, &signature)]);
                let encrypted = seal(&key, b"PS-Msg06", &data)?;
                self.store
                    .add_first(controller_id, peer_key)
                    .await
                    .map_err(store_error)?;
                Ok(tlv(&[(STATE, &[6]), (ENCRYPTED, &encrypted)]))
            }
            _ => Err(AUTH),
        }
    }

    pub(super) fn verify(
        &self,
        handshake: &mut Handshake,
        body: &[u8],
    ) -> (Response, Option<Secure>) {
        let Ok(fields) = fields(body) else {
            return (failure(2, UNKNOWN), None);
        };
        let state = byte(&fields, STATE).unwrap_or(0);
        match self.verify_step(handshake, &fields, state) {
            Ok((body, session)) => (Response::tlv(body), session),
            Err(error) => {
                handshake.verify = None;
                (failure(if state == 3 { 4 } else { 2 }, error), None)
            }
        }
    }

    fn verify_step(
        &self,
        handshake: &mut Handshake,
        fields: &Fields,
        state: u8,
    ) -> Result<(Vec<u8>, Option<Secure>), Failure> {
        if !self.store.paired() || handshake.setup.is_some() {
            return Err(AUTH);
        }
        match state {
            1 if handshake.verify.is_none() => {
                let client = get::<32>(fields, PUBLIC)?;
                let secret = StaticSecret::from(private::random::<32>().map_err(|_| UNKNOWN)?);
                let server = PublicKey::from(&secret).to_bytes();
                let shared = secret.diffie_hellman(&PublicKey::from(client));
                if !shared.was_contributory() {
                    return Err(AUTH);
                }
                let shared = Zeroizing::new(shared.to_bytes());
                let id = self.store.id.as_bytes();
                let signature = self
                    .store
                    .signing
                    .sign(&concat(&[&server, id, &client]))
                    .to_bytes();
                let key = derive(
                    &*shared,
                    b"Pair-Verify-Encrypt-Salt",
                    b"Pair-Verify-Encrypt-Info",
                )?;
                let encrypted = seal(
                    &key,
                    b"PV-Msg02",
                    &tlv(&[(ID, id), (SIGNATURE, &signature)]),
                )?;
                handshake.verify = Some(Verify {
                    shared,
                    key,
                    client,
                    server,
                });
                Ok((
                    tlv(&[(STATE, &[2]), (PUBLIC, &server), (ENCRYPTED, &encrypted)]),
                    None,
                ))
            }
            3 => {
                let Verify {
                    shared,
                    key,
                    client,
                    server,
                } = handshake.verify.take().ok_or(AUTH)?;
                let data = open(&key, b"PV-Msg03", value(fields, ENCRYPTED)?)?;
                let inner = self::fields(&data)?;
                let id = identifier(&inner)?;
                let peer = self.store.peer(&id).ok_or(AUTH)?;
                check_signature(
                    &peer.key,
                    &concat(&[&client, id.as_bytes(), &server]),
                    &get::<64>(&inner, SIGNATURE)?,
                )?;
                Ok((
                    tlv(&[(STATE, &[4])]),
                    Some(Secure {
                        id,
                        peer_key: peer.key,
                        read_key: derive(
                            &*shared,
                            b"Control-Salt",
                            b"Control-Write-Encryption-Key",
                        )?,
                        write_key: derive(
                            &*shared,
                            b"Control-Salt",
                            b"Control-Read-Encryption-Key",
                        )?,
                    }),
                ))
            }
            _ => Err(AUTH),
        }
    }

    pub(super) async fn manage(&self, session: &Secure, body: &[u8]) -> Response {
        match self.manage_step(session, body).await {
            Ok(fields) => Response::tlv(fields),
            Err(error) => failure(2, error),
        }
    }

    async fn manage_step(&self, session: &Secure, body: &[u8]) -> Result<Vec<u8>, Failure> {
        let fields = fields(body)?;
        if byte(&fields, STATE)? != 1 {
            return Err(UNKNOWN);
        }
        match byte(&fields, METHOD)? {
            3 => {
                let id = identifier(&fields)?;
                let key = get::<32>(&fields, PUBLIC)?;
                let admin = match byte(&fields, PERMISSIONS)? {
                    0 => false,
                    1 => true,
                    _ => return Err(UNKNOWN),
                };
                self.store
                    .add(
                        session.id.clone(),
                        session.peer_key,
                        id,
                        Peer { key, admin },
                    )
                    .await
                    .map_err(store_error)?;
            }
            4 => self
                .store
                .remove(session.id.clone(), session.peer_key, identifier(&fields)?)
                .await
                .map_err(store_error)?,
            5 => {
                let peers = self
                    .store
                    .peers(&session.id, &session.peer_key)
                    .ok_or(AUTH)?;
                let mut body = Vec::new();
                let mut writer = Tlv8Writer::new(&mut body);
                writer.push_u8(STATE, 2);
                for (index, (id, peer)) in peers.into_iter().enumerate() {
                    if index > 0 {
                        writer.push_separator();
                    }
                    writer.push_str(ID, &id);
                    writer.push(PUBLIC, &peer.key);
                    writer.push_u8(PERMISSIONS, u8::from(peer.admin));
                }
                return Ok(body);
            }
            _ => return Err(UNKNOWN),
        }
        Ok(tlv(&[(STATE, &[2])]))
    }
}

fn check_signature(public: &[u8; 32], message: &[u8], signature: &[u8; 64]) -> Result<(), Failure> {
    let key = VerifyingKey::from_bytes(public).map_err(|_| AUTH)?;
    key.verify_strict(message, &Signature::from_bytes(signature))
        .map_err(|_| AUTH)
}
fn concat(parts: &[&[u8]]) -> Zeroizing<Vec<u8>> {
    Zeroizing::new(parts.concat())
}
fn derive(shared: &[u8], salt: &[u8], info: &[u8]) -> Result<Zeroizing<[u8; 32]>, Failure> {
    let mut key = Zeroizing::new([0; 32]);
    Hkdf::<Sha512>::new(Some(salt), shared)
        .expand(info, &mut *key)
        .map_err(|_| UNKNOWN)?;
    Ok(key)
}
fn nonce(label: &[u8; 8]) -> [u8; 12] {
    let mut nonce = [0; 12];
    nonce[4..].copy_from_slice(label);
    nonce
}
fn open(key: &[u8; 32], label: &[u8; 8], encrypted: &[u8]) -> Result<Vec<u8>, Failure> {
    ChaCha20Poly1305::new(key.into())
        .decrypt(&nonce(label).into(), encrypted)
        .map_err(|_| AUTH)
}
fn seal(key: &[u8; 32], label: &[u8; 8], data: &[u8]) -> Result<Vec<u8>, Failure> {
    ChaCha20Poly1305::new(key.into())
        .encrypt(&nonce(label).into(), data)
        .map_err(|_| UNKNOWN)
}
fn tlv(items: &[(u8, &[u8])]) -> Vec<u8> {
    let mut buf = Vec::new();
    let mut encoder = Tlv8Writer::new(&mut buf);
    for (tag, value) in items {
        encoder.push(*tag, value);
    }
    buf
}
fn failure(state: u8, error: Failure) -> Response {
    Response::tlv(tlv(&[(STATE, &[state]), (ERROR, &[error.0])]))
}
fn fields(bytes: &[u8]) -> Result<Fields, Failure> {
    let result = Tlv8Reader::parse(bytes).map_err(|_| UNKNOWN)?;
    let mut seen = [false; 256];
    if result
        .iter()
        .any(|(tag, _)| std::mem::replace(&mut seen[usize::from(*tag)], true))
    {
        return Err(UNKNOWN);
    }
    Ok(result)
}
fn value(fields: &Fields, tag: u8) -> Result<&[u8], Failure> {
    fields
        .iter()
        .find(|(key, _)| *key == tag)
        .map(|(_, value)| value.as_slice())
        .ok_or(UNKNOWN)
}
fn get<const N: usize>(fields: &Fields, tag: u8) -> Result<[u8; N], Failure> {
    value(fields, tag)?.try_into().map_err(|_| UNKNOWN)
}
fn byte(fields: &Fields, tag: u8) -> Result<u8, Failure> {
    Ok(get::<1>(fields, tag)?[0])
}
fn identifier(fields: &Fields) -> Result<String, Failure> {
    let id = std::str::from_utf8(value(fields, ID)?).map_err(|_| UNKNOWN)?;
    if valid_id(id) {
        Ok(id.to_owned())
    } else {
        Err(UNKNOWN)
    }
}
fn store_error(error: StoreError) -> Failure {
    match error {
        StoreError::Denied => AUTH,
        StoreError::Full => MAX_PEERS,
        StoreError::Storage => UNKNOWN,
    }
}
