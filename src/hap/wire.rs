use std::io;

use chacha20poly1305::{
    ChaCha20Poly1305, KeyInit,
    aead::{Aead, Payload},
};
use socket2::{SockRef, TcpKeepalive};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::{Duration, timeout},
};

const MAX_HEAD: usize = 8192;
const MAX_BODY: usize = 16_384;
const MAX_FRAME: usize = 1024;
const TAG: usize = 16;

pub(super) struct Request {
    pub(super) method: String,
    pub(super) target: String,
    pub(super) body: Vec<u8>,
    pub(super) close: bool,
}

pub(super) struct Response {
    pub(super) status: u16,
    pub(super) content_type: &'static str,
    pub(super) body: Vec<u8>,
}
impl Response {
    pub(super) fn empty(status: u16) -> Self {
        Self {
            status,
            content_type: "application/hap+json",
            body: Vec::new(),
        }
    }
    pub(super) fn json(status: u16, body: serde_json::Value) -> Self {
        Self {
            status,
            content_type: "application/hap+json",
            body: body.to_string().into_bytes(),
        }
    }
    pub(super) fn tlv(body: Vec<u8>) -> Self {
        Self {
            status: 200,
            content_type: "application/pairing+tlv8",
            body,
        }
    }
}

pub(super) struct Wire {
    socket: TcpStream,
    pending: Vec<u8>,
    plaintext: Vec<u8>,
    keys: Option<(Cipher, Cipher)>,
}

struct Cipher {
    cipher: ChaCha20Poly1305,
    nonce: u64,
}
impl Cipher {
    fn new(key: &[u8; 32]) -> Self {
        Self {
            cipher: ChaCha20Poly1305::new(key.into()),
            nonce: 0,
        }
    }
    fn next_nonce(&mut self) -> io::Result<[u8; 12]> {
        let mut nonce = [0; 12];
        nonce[4..].copy_from_slice(&self.nonce.to_le_bytes());
        self.nonce = self.nonce.checked_add(1).ok_or_else(invalid)?;
        Ok(nonce)
    }
    fn decrypt(&mut self, len: &[u8; 2], bytes: &[u8]) -> io::Result<Vec<u8>> {
        let nonce = self.next_nonce()?;
        self.cipher
            .decrypt(
                &nonce.into(),
                Payload {
                    aad: len,
                    msg: bytes,
                },
            )
            .map_err(|_| invalid())
    }
    fn encrypt(&mut self, bytes: &[u8]) -> io::Result<Vec<u8>> {
        let nonce = self.next_nonce()?;
        let len = (bytes.len() as u16).to_le_bytes();
        let ciphertext = self
            .cipher
            .encrypt(
                &nonce.into(),
                Payload {
                    aad: &len,
                    msg: bytes,
                },
            )
            .map_err(|_| invalid())?;
        let mut frame = Vec::with_capacity(2 + ciphertext.len());
        frame.extend_from_slice(&len);
        frame.extend_from_slice(&ciphertext);
        Ok(frame)
    }
}

impl Wire {
    pub(super) fn new(socket: TcpStream) -> Self {
        Self {
            socket,
            pending: Vec::new(),
            plaintext: Vec::new(),
            keys: None,
        }
    }

    pub(super) fn secure(&mut self, read: &[u8; 32], write: &[u8; 32]) -> io::Result<()> {
        if !self.plaintext.is_empty() || !self.pending.is_empty() || self.keys.is_some() {
            return Err(invalid());
        }
        self.keys = Some((Cipher::new(read), Cipher::new(write)));
        let keepalive = TcpKeepalive::new().with_time(Duration::from_secs(60));
        #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
        let keepalive = keepalive.with_interval(Duration::from_secs(10));
        if let Err(error) = SockRef::from(&self.socket).set_tcp_keepalive(&keepalive) {
            tracing::debug!(kind = ?error.kind(), "HomeKit TCP keepalive setup failed");
        }
        Ok(())
    }

    pub(super) async fn read(&mut self) -> io::Result<Option<Request>> {
        loop {
            if let Some((request, used)) = parse(&self.plaintext)? {
                self.plaintext.drain(..used);
                return Ok(Some(request));
            }
            if let Some((read, _)) = &mut self.keys
                && self.pending.len() >= 2
            {
                let header = [self.pending[0], self.pending[1]];
                let len = usize::from(u16::from_le_bytes(header));
                if len == 0 || len > MAX_FRAME {
                    return Err(invalid());
                }
                let end = 2 + len + TAG;
                if self.pending.len() >= end {
                    self.plaintext
                        .extend_from_slice(&read.decrypt(&header, &self.pending[2..end])?);
                    self.pending.drain(..end);
                    continue;
                }
            }
            let mut buffer = [0; MAX_FRAME];
            let count = self.socket.read(&mut buffer).await?;
            if count == 0 {
                return if self.pending.is_empty() && self.plaintext.is_empty() {
                    Ok(None)
                } else {
                    Err(invalid())
                };
            }
            if self.keys.is_some() {
                self.pending.extend_from_slice(&buffer[..count]);
            } else {
                self.plaintext.extend_from_slice(&buffer[..count]);
            }
        }
    }

    pub(super) async fn write(
        &mut self,
        response: Response,
        event: bool,
        close: bool,
    ) -> io::Result<()> {
        let version = if event { "EVENT/1.0" } else { "HTTP/1.1" };
        let reason = match response.status {
            200 => "OK",
            204 => "No Content",
            207 => "Multi-Status",
            400 => "Bad Request",
            404 => "Not Found",
            470 => "Connection Authorization Required",
            _ => "Error",
        };
        let connection_header = if close { "Connection: close\r\n" } else { "" };
        let headers = match response.status {
            204 => String::new(),
            _ if response.body.is_empty() => "Content-Length: 0\r\n".into(),
            _ => format!(
                "Content-Type: {}\r\nContent-Length: {}\r\n",
                response.content_type,
                response.body.len()
            ),
        };
        let mut message = format!(
            "{version} {} {reason}\r\n{headers}{connection_header}\r\n",
            response.status
        )
        .into_bytes();
        message.extend_from_slice(&response.body);
        timeout(Duration::from_secs(5), async {
            if let Some((_, write)) = &mut self.keys {
                for chunk in message.chunks(MAX_FRAME) {
                    self.socket.write_all(&write.encrypt(chunk)?).await?;
                }
            } else {
                self.socket.write_all(&message).await?;
            }
            Ok(())
        })
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "HAP write deadline"))?
    }
}

fn parse(bytes: &[u8]) -> io::Result<Option<(Request, usize)>> {
    let mut headers = [httparse::EMPTY_HEADER; 24];
    let mut parsed = httparse::Request::new(&mut headers);
    let head = match parsed.parse(bytes).map_err(|_| invalid())? {
        httparse::Status::Partial if bytes.len() < MAX_HEAD => return Ok(None),
        httparse::Status::Complete(head) if head <= MAX_HEAD && parsed.version == Some(1) => head,
        _ => return Err(invalid()),
    };
    let mut length = None;
    let mut close = false;
    for header in parsed.headers.iter() {
        if header.name.eq_ignore_ascii_case("connection") {
            close |= header
                .value
                .split(|&byte| byte == b',')
                .any(|token| token.trim_ascii().eq_ignore_ascii_case(b"close"));
        }
        if header.name.eq_ignore_ascii_case("transfer-encoding") {
            return Err(invalid());
        }
        if header.name.eq_ignore_ascii_case("content-length") {
            if length.is_some() || !header.value.iter().all(u8::is_ascii_digit) {
                return Err(invalid());
            }
            length = Some(
                std::str::from_utf8(header.value)
                    .ok()
                    .and_then(|len| len.parse::<usize>().ok())
                    .filter(|len| *len <= MAX_BODY)
                    .ok_or_else(invalid)?,
            );
        }
    }
    let end = head + length.unwrap_or(0);
    let path = parsed
        .path
        .filter(|path| path.starts_with('/') && !path.starts_with("//"))
        .ok_or_else(invalid)?;
    if bytes.len() < end {
        return Ok(None);
    }
    Ok(Some((
        Request {
            method: parsed.method.ok_or_else(invalid)?.to_owned(),
            target: path.to_owned(),
            body: bytes[head..end].to_vec(),
            close,
        },
        end,
    )))
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "invalid HAP frame or HTTP message",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_fragmented_http_and_rejects_ambiguous_messages() {
        assert!(
            parse(b"POST /pair-setup HTTP/1.1\r\nContent-Length: 4\r\n\r\nab")
                .unwrap()
                .is_none()
        );
        assert!(
            parse(b"GET / HTTP/1.1\r\nContent-Length: 0\r\nContent-Length: 1\r\n\r\n").is_err()
        );
        assert!(parse(b"GET / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n").is_err());
    }
    #[tokio::test]
    async fn no_content_has_no_body_headers() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap())
            .await
            .unwrap();
        let (socket, _) = listener.accept().await.unwrap();
        let mut wire = Wire::new(socket);
        wire.write(Response::empty(204), false, false)
            .await
            .unwrap();
        drop(wire);
        let mut bytes = Vec::new();
        client.read_to_end(&mut bytes).await.unwrap();
        assert_eq!(bytes, b"HTTP/1.1 204 No Content\r\n\r\n");
    }

    #[tokio::test]
    async fn reassembles_records_and_http_messages_across_tcp_chunks() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap())
            .await
            .unwrap();
        let (socket, _) = listener.accept().await.unwrap();
        let read_key = [0x2a; 32];
        let mut wire = Wire::new(socket);
        wire.secure(&read_key, &[0x63; 32]).unwrap();
        let body = vec![b'x'; MAX_FRAME + 7];
        let first = format!(
            "POST /test HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            body.len()
        );
        let mut bytes = first.into_bytes();
        bytes.extend_from_slice(&body);
        bytes.extend_from_slice(b"GET /accessories HTTP/1.1\r\nHost: localhost\r\n\r\n");
        let mut sender = Cipher::new(&read_key);
        let mut frames = bytes
            .chunks(MAX_FRAME)
            .flat_map(|part| sender.encrypt(part).unwrap())
            .collect::<Vec<_>>();
        frames.extend(sender.encrypt(b"GET /after HTTP/1.1\r\n\r\n").unwrap());
        // Force a read while only one byte of the HAP length header is available.
        client.write_all(&frames[..1]).await.unwrap();
        assert!(
            tokio::time::timeout(Duration::from_millis(20), wire.read())
                .await
                .is_err()
        );
        client.write_all(&frames[1..]).await.unwrap();
        let request = wire.read().await.unwrap().unwrap();
        assert_eq!(
            (
                request.method.as_str(),
                request.target.as_str(),
                request.body
            ),
            ("POST", "/test", body)
        );
        assert_eq!(wire.read().await.unwrap().unwrap().target, "/accessories");
        assert_eq!(wire.read().await.unwrap().unwrap().target, "/after");
        client.shutdown().await.unwrap();
        assert!(wire.read().await.unwrap().is_none());
    }

    #[test]
    fn record_matches_independent_nonce_and_aad_vector() {
        // ChaCha20Poly1305 from Python cryptography, with counter 257 and the
        // little-endian record length used as associated data.
        let key = std::array::from_fn(|index| index as u8);
        let message = b"GET /accessories HTTP/1.1\r\n\r\n";
        let expected = "1d00cdc4c3e7e3c0dd749dc4128dffdff6cfdf6ad349e356605f69faa8bdf1528bf139542c3f408f5460d14f8700f9";
        let frame: Vec<_> = expected
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|digits| u8::from_str_radix(std::str::from_utf8(digits).unwrap(), 16).unwrap())
            .collect();
        let mut sender = Cipher::new(&key);
        sender.nonce = 257;
        assert_eq!(sender.encrypt(message).unwrap(), frame);
        let mut receiver = Cipher::new(&key);
        receiver.nonce = 257;
        assert_eq!(
            receiver
                .decrypt(&[frame[0], frame[1]], &frame[2..])
                .unwrap(),
            message
        );
    }

    #[test]
    fn rejects_corrupt_and_replayed_records() {
        let mut sender = Cipher::new(&[1; 32]);
        let mut receiver = Cipher::new(&[1; 32]);
        let frame = sender.encrypt(b"hello").unwrap();
        let len = [frame[0], frame[1]];
        assert_eq!(receiver.decrypt(&len, &frame[2..]).unwrap(), b"hello");
        assert!(receiver.decrypt(&len, &frame[2..]).is_err());
        assert!(Cipher::new(&[2; 32]).decrypt(&len, &frame[2..]).is_err());
    }
}
