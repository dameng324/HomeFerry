use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    io,
    path::Path,
    sync::{Arc, Mutex, RwLock},
};

use ed25519_dalek::{SigningKey, VerifyingKey};
use redb::{Database, ReadableTable, TableDefinition};
use serde::{Deserialize, Serialize};
use zeroize::{ZeroizeOnDrop, Zeroizing};

use crate::{miot::Mapped, private};

const TABLE: TableDefinition<&str, &[u8]> = TableDefinition::new("hap_v1");
const MAX_PEERS: usize = 16;

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Topology {
    pub(super) switch_name: String,
    pub(super) second_switch: bool,
    #[serde(default)]
    pub(super) live: bool,
    pub(super) schema: u16,
    pub(super) firmware: String,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Peer {
    pub(super) key: [u8; 32],
    pub(super) admin: bool,
}

#[derive(Clone, Serialize, Deserialize, ZeroizeOnDrop)]
struct DiskState {
    seed: [u8; 32],
    device: [u8; 6],
    revision: u16,
    #[zeroize(skip)]
    topology: Topology,
    #[zeroize(skip)]
    peers: BTreeMap<String, Peer>,
    #[serde(default)]
    #[zeroize(skip)]
    allocations: BTreeMap<String, u64>,
    #[serde(default)]
    catalog_hash: [u8; 32],
    #[serde(default)]
    #[zeroize(skip)]
    catalog_link: Option<[u8; 16]>,
    #[serde(default)]
    #[zeroize(skip)]
    layout: BTreeMap<u64, Mapped>,
}

pub(super) struct Store {
    db: Database,
    state: RwLock<DiskState>,
    writer: Mutex<()>,
    pub(super) signing: SigningKey,
    pub(super) id: String,
    pub(super) setup_id: String,
    pub(super) host_label: String,
    pub(super) updates: tokio::sync::watch::Sender<bool>,
}

#[derive(Debug)]
pub(super) enum StoreError {
    Denied,
    Full,
    Storage,
}

impl Store {
    pub(super) fn open(directory: &Path, topology: Topology) -> io::Result<Self> {
        let db = private::database(directory, "hap.redb")?;
        let tx = db.begin_write().map_err(storage_error)?;
        let state = {
            let mut table = tx.open_table(TABLE).map_err(storage_error)?;
            let saved: Option<DiskState> = table
                .get("bridge")
                .map_err(storage_error)?
                .map(|value| serde_json::from_slice(value.value()))
                .transpose()
                .map_err(storage_error)?;
            let mut state = match saved {
                Some(state) if valid(&state) => state,
                Some(_) => return Err(storage_error(())),
                None => {
                    let seed = private::random()?;
                    let mut device = private::random::<6>()?;
                    device[0] = (device[0] & 0xfc) | 0x02;
                    DiskState {
                        seed,
                        device,
                        revision: 1,
                        topology: topology.clone(),
                        peers: BTreeMap::new(),
                        allocations: BTreeMap::new(),
                        catalog_hash: [0; 32],
                        catalog_link: None,
                        layout: BTreeMap::new(),
                    }
                }
            };
            if state.topology != topology {
                if state.topology.schema > topology.schema {
                    return Err(storage_error(()));
                }
                state.topology = topology;
                state.revision = state.revision.checked_add(1).unwrap_or(1);
            }
            let bytes = Zeroizing::new(serde_json::to_vec(&state).map_err(storage_error)?);
            table
                .insert("bridge", bytes.as_slice())
                .map_err(storage_error)?;
            state
        };
        tx.commit().map_err(storage_error)?;
        let id = state.device.map(|b| format!("{b:02X}")).join(":");
        let host_label = state.device.map(|b| format!("{b:02x}")).join("");
        Ok(Self {
            signing: SigningKey::from_bytes(&state.seed),
            id,
            host_label,
            setup_id: super::setup_qr::setup_id(state.device),
            updates: tokio::sync::watch::channel(!state.peers.is_empty()).0,
            db,
            state: RwLock::new(state),
            writer: Mutex::new(()),
        })
    }

    pub(super) fn generated_setup_code(&self) -> io::Result<Zeroizing<String>> {
        const KEY: &str = "generated_setup_code";
        let tx = self.db.begin_write().map_err(storage_error)?;
        let code = {
            let mut table = tx.open_table(TABLE).map_err(storage_error)?;
            let saved = table
                .get(KEY)
                .map_err(storage_error)?
                .map(|value| {
                    let raw = value.value();
                    if raw.len() != 10 {
                        return Err(storage_error(()));
                    }
                    let raw = std::str::from_utf8(raw).map_err(storage_error)?;
                    super::canonical_code(Zeroizing::new(raw.to_owned()))
                        .ok_or_else(|| storage_error(()))
                })
                .transpose()?;
            if let Some(code) = saved {
                return Ok(code);
            }
            let code = new_setup_code()?;
            table.insert(KEY, code.as_bytes()).map_err(storage_error)?;
            code
        };
        tx.commit().map_err(storage_error)?;
        Ok(code)
    }

    pub(super) fn revision(&self) -> u16 {
        self.state.read().expect("HAP state lock").revision
    }

    pub(super) async fn refresh_configuration(self: &Arc<Self>) -> Result<u16, StoreError> {
        self.edit(|state| {
            state.revision = state.revision.checked_add(1).unwrap_or(1);
            Ok(state.revision)
        })
        .await
    }

    pub(super) async fn reset_pairings(self: &Arc<Self>) -> Result<u16, StoreError> {
        self.edit(|state| {
            if !state.peers.is_empty() {
                state.peers.clear();
                state.revision = state.revision.checked_add(1).unwrap_or(1);
            }
            Ok(state.revision)
        })
        .await
    }

    pub(super) fn saved_catalog(
        &self,
        link: Option<[u8; 16]>,
    ) -> (BTreeMap<u64, Mapped>, Option<[u8; 32]>) {
        let state = self.state.read().expect("HAP state lock");
        if link.is_some() && state.catalog_link == link {
            (state.layout.clone(), Some(state.catalog_hash))
        } else {
            (BTreeMap::new(), None)
        }
    }

    pub(super) async fn catalog(
        self: &Arc<Self>,
        devices: Vec<Mapped>,
        link: Option<[u8; 16]>,
        fingerprint: [u8; 32],
    ) -> Result<BTreeMap<u64, Mapped>, StoreError> {
        self.edit(move |state| {
            if devices.len() >= super::MAX_ACCESSORIES {
                return Err(StoreError::Full);
            }
            let mut layout = BTreeMap::new();
            for device in devices {
                let key = allocation_key(&device);
                let aid = if let Some(aid) = state.allocations.get(key.as_ref()) {
                    *aid
                } else {
                    let aid = (state.allocations.len() as u64)
                        .checked_add(4)
                        .ok_or(StoreError::Full)?;
                    state.allocations.insert(key.into_owned(), aid);
                    aid
                };
                if layout.insert(aid, device).is_some() {
                    return Err(StoreError::Full);
                }
            }
            if state.catalog_hash != fingerprint {
                state.catalog_hash = fingerprint;
                state.revision = state.revision.checked_add(1).unwrap_or(1);
            }
            state.catalog_link = link;
            state.layout.clone_from(&layout);
            Ok(layout)
        })
        .await
    }

    pub(super) fn peer(&self, id: &str) -> Option<Peer> {
        self.state.read().ok()?.peers.get(id).cloned()
    }
    pub(super) fn peers(&self, caller: &str, key: &[u8; 32]) -> Option<BTreeMap<String, Peer>> {
        let state = self.state.read().ok()?;
        admin(&state, caller, key).ok()?;
        Some(state.peers.clone())
    }
    pub(super) fn paired(&self) -> bool {
        *self.updates.borrow()
    }

    pub(super) async fn add_first(
        self: &Arc<Self>,
        id: String,
        key: [u8; 32],
    ) -> Result<(), StoreError> {
        self.edit(move |state| {
            if !state.peers.is_empty() {
                return Err(StoreError::Denied);
            }
            state.peers.insert(id, Peer { key, admin: true });
            Ok(())
        })
        .await
    }

    pub(super) async fn add(
        self: &Arc<Self>,
        caller: String,
        key: [u8; 32],
        id: String,
        peer: Peer,
    ) -> Result<(), StoreError> {
        self.edit(move |state| {
            admin(state, &caller, &key)?;
            match state.peers.get(&id) {
                Some(existing) if existing.key != peer.key => return Err(StoreError::Denied),
                None if state.peers.len() >= MAX_PEERS => return Err(StoreError::Full),
                _ => (),
            }
            state.peers.insert(id, peer);
            Ok(())
        })
        .await
    }

    pub(super) async fn remove(
        self: &Arc<Self>,
        caller: String,
        key: [u8; 32],
        id: String,
    ) -> Result<(), StoreError> {
        self.edit(move |state| {
            admin(state, &caller, &key)?;
            state.peers.remove(&id);
            Ok(())
        })
        .await
    }

    async fn edit<T: Send + 'static>(
        self: &Arc<Self>,
        edit: impl FnOnce(&mut DiskState) -> Result<T, StoreError> + Send + 'static,
    ) -> Result<T, StoreError> {
        let store = Arc::clone(self);
        tokio::task::spawn_blocking(move || {
            let _writer = store.writer.lock().map_err(|_| StoreError::Storage)?;
            let mut next = store.state.read().map_err(|_| StoreError::Storage)?.clone();
            let result = edit(&mut next)?;
            if !next.peers.values().any(|peer| peer.admin) {
                next.peers.clear();
            }
            if !valid(&next) {
                return Err(StoreError::Denied);
            }
            let tx = store.db.begin_write().map_err(|_| StoreError::Storage)?;
            {
                let mut table = tx.open_table(TABLE).map_err(|_| StoreError::Storage)?;
                let bytes =
                    Zeroizing::new(serde_json::to_vec(&next).map_err(|_| StoreError::Storage)?);
                table
                    .insert("bridge", bytes.as_slice())
                    .map_err(|_| StoreError::Storage)?;
            }
            tx.commit().map_err(|_| StoreError::Storage)?;
            let paired = !next.peers.is_empty();
            *store.state.write().map_err(|_| StoreError::Storage)? = next;
            store.updates.send_replace(paired);
            Ok(result)
        })
        .await
        .map_err(|_| StoreError::Storage)?
    }
}

fn new_setup_code() -> io::Result<Zeroizing<String>> {
    const VALUES: u32 = 100_000_000;
    loop {
        let number = u32::from_le_bytes(private::random()?);
        // Reject the incomplete range so all allowed PINs are equally likely.
        if number < (u32::MAX / VALUES) * VALUES
            && let Some(code) =
                super::canonical_code(Zeroizing::new(format!("{:08}", number % VALUES)))
        {
            return Ok(code);
        }
    }
}

pub(super) fn allocation_key(device: &Mapped) -> Cow<'_, str> {
    if let Some((channel, generation)) = device.relay_identity {
        Cow::Owned(format!("relay/{channel}/{generation}/{}", device.key))
    } else if device.airer_light {
        Cow::Owned(format!("airer-light/{}", device.key))
    } else {
        Cow::Borrowed(&device.key)
    }
}

fn valid(state: &DiskState) -> bool {
    state.revision != 0
        && state
            .allocations
            .values()
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .eq(4..4 + state.allocations.len() as u64)
        && state.layout.len() < super::MAX_ACCESSORIES
        && (state.catalog_link.is_some() || state.layout.is_empty())
        && state.layout.iter().all(|(aid, device)| {
            state.allocations.get(allocation_key(device).as_ref()) == Some(aid)
                && device.capabilities.len() <= 12
        })
        && state.peers.len() <= MAX_PEERS
        && (state.peers.is_empty() || state.peers.values().any(|p| p.admin))
        && state.peers.iter().all(|(id, p)| {
            valid_id(id) && VerifyingKey::from_bytes(&p.key).is_ok_and(|key| !key.is_weak())
        })
}

pub(super) fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_graphic())
}
fn storage_error(_: impl Sized) -> io::Error {
    io::Error::other(
        "Cannot read or write hap.redb in HOMEFERRY_STATE_DIR. Check database integrity, ownership and available disk space.",
    )
}
fn admin(state: &DiskState, id: &str, key: &[u8; 32]) -> Result<(), StoreError> {
    if state
        .peers
        .get(id)
        .is_some_and(|p| p.admin && &p.key == key)
    {
        Ok(())
    } else {
        Err(StoreError::Denied)
    }
}
