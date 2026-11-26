use std::io::Read;

use base64::{Engine, engine::general_purpose::STANDARD};
use rc4::{KeyInit, Rc4, StreamCipher};
use reqwest::header::HeaderValue;
use sha1::{Digest, Sha1};
use sha2::Sha256;
use zeroize::Zeroizing;

use super::Error;
use crate::mi_account::{Session, cookie_valid, key_valid, minute};

pub(super) struct Wire {
    key: Zeroizing<[u8; 32]>,
}

type Form = Zeroizing<Vec<(String, String)>>;

impl Wire {
    pub(super) fn prepare(
        session: &Session,
        endpoint: &str,
        json: &str,
    ) -> Result<(Self, Form, HeaderValue), Error> {
        if !cookie_valid(&session.service_token)
            || !cookie_valid(&session.user_id)
            || !key_valid(&session.security)
        {
            return Err(Error::Unauthorized);
        }
        let mut nonce = crate::private::random::<12>().map_err(|_| Error::Unavailable)?;
        nonce[8..].copy_from_slice(&minute().to_be_bytes());
        let (wire, form) = Self::sign(&session.security, nonce, endpoint, json)?;
        let mut cookie = Zeroizing::new(format!(
            "userId={}; serviceToken={}; yetAnotherServiceToken={}; locale=zh_CN",
            session.user_id, session.service_token, session.service_token
        ));
        if let Some(cuser) = session.cuser.as_deref().filter(|value| cookie_valid(value)) {
            cookie.push_str("; cUserId=");
            cookie.push_str(cuser);
        }
        let mut cookie = HeaderValue::from_str(&cookie).map_err(|_| Error::Unauthorized)?;
        cookie.set_sensitive(true);
        Ok((wire, form, cookie))
    }

    fn sign(
        security: &str,
        nonce: [u8; 12],
        endpoint: &str,
        json: &str,
    ) -> Result<(Self, Form), Error> {
        let security_bytes =
            Zeroizing::new(STANDARD.decode(security).map_err(|_| Error::Unauthorized)?);
        let mut digest = Sha256::new();
        digest.update(&*security_bytes);
        digest.update(nonce);
        let wire = Self {
            key: Zeroizing::new(digest.finalize().into()),
        };
        let key = Zeroizing::new(STANDARD.encode(wire.key.as_slice()));
        let path = endpoint.strip_prefix("/app").ok_or(Error::Incomplete)?;
        let digest = signature(path, &[("data", json)], &key);
        let mut cipher = wire.stream()?;
        let data = encrypt(&mut cipher, json);
        let legacy_hash = encrypt(&mut cipher, &digest);
        let signed = signature(path, &[("data", &data), ("rc4_hash__", &legacy_hash)], &key);
        let form = [
            ("data", data),
            ("rc4_hash__", legacy_hash),
            ("signature", signed),
            ("ssecurity", security.to_owned()),
            ("_nonce", STANDARD.encode(nonce)),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v))
        .collect();
        Ok((wire, Zeroizing::new(form)))
    }

    pub(super) fn decode(
        &self,
        body: &[u8],
        gzip: bool,
        limit: usize,
    ) -> Result<Zeroizing<Vec<u8>>, Error> {
        if body
            .iter()
            .copied()
            .find(|byte| !byte.is_ascii_whitespace())
            == Some(b'{')
            && !gzip
        {
            return Ok(Zeroizing::new(body.to_vec()));
        }
        let text = std::str::from_utf8(body).map_err(|_| Error::Incomplete)?;
        let mut bytes = Zeroizing::new(
            STANDARD
                .decode(text.trim())
                .map_err(|_| Error::Incomplete)?,
        );
        self.stream()?.apply_keystream(&mut bytes);
        if !gzip {
            return Ok(bytes);
        }
        let mut decoder = flate2::read::GzDecoder::new(bytes.as_slice()).take((limit + 1) as u64);
        let mut decoded = Zeroizing::new(Vec::new());
        decoder
            .read_to_end(&mut decoded)
            .map_err(|_| Error::Incomplete)?;
        if decoded.len() > limit {
            return Err(Error::Limit);
        }
        Ok(decoded)
    }

    fn stream(&self) -> Result<Rc4, Error> {
        // Legacy packet encoding required by this gateway, always carried over verified TLS.
        let mut cipher = Rc4::new_from_slice(self.key.as_slice()).map_err(|_| Error::Incomplete)?;
        let mut discard = Zeroizing::new([0; 1024]);
        cipher.apply_keystream(discard.as_mut_slice());
        Ok(cipher)
    }
}

fn encrypt(cipher: &mut Rc4, text: &str) -> String {
    let mut bytes = Zeroizing::new(text.as_bytes().to_vec());
    cipher.apply_keystream(&mut bytes);
    STANDARD.encode(&bytes)
}

fn signature(path: &str, fields: &[(&str, &str)], key: &str) -> String {
    let mut hash = Sha1::new();
    hash.update(b"POST&");
    hash.update(path);
    for (field, value) in fields {
        hash.update(b"&");
        hash.update(field);
        hash.update(b"=");
        hash.update(value);
    }
    hash.update(b"&");
    hash.update(key);
    STANDARD.encode(hash.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepared_session_payload_round_trips_and_reply_is_bounded() {
        let security = STANDARD.encode([8; 16]);
        let (wire, form) = Wire::sign(
            &security,
            [7; 12],
            "/app/miotspec/prop/get",
            "{\"params\":[]}",
        )
        .unwrap();
        assert_eq!(form[0], ("data".into(), "EInhi8HSvsWj/OMrJA==".into()));
        assert_eq!(
            form[1],
            (
                "rc4_hash__".into(),
                "CSusgti85xR7EYRQyfhVPt+Z7NfXzvWZoPw6Cw==".into()
            )
        );
        assert_eq!(
            form[2],
            ("signature".into(), "ZWZSLUNbje6mCdFZAQvVVorSiDo=".into())
        );
        assert_eq!(
            wire.decode(form[0].1.as_bytes(), false, 128)
                .unwrap()
                .as_slice(),
            b"{\"params\":[]}"
        );
        assert!(wire.decode(b"bad base64", false, 128).is_err());
    }
}
