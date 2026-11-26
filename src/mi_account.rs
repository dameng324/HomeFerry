use std::{
    fmt::Write as _,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::{Client, Response, StatusCode, header};
use serde::{Deserialize, Serialize};
use url::Url;
use zeroize::{ZeroizeOnDrop, Zeroizing};

use crate::private;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Region {
    #[default]
    Cn,
    De,
    Sg,
    Us,
    Ru,
    I2,
}

impl Region {
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Cn => "cn",
            Self::De => "de",
            Self::Sg => "sg",
            Self::Us => "us",
            Self::Ru => "ru",
            Self::I2 => "i2",
        }
    }

    pub(crate) fn origin(self) -> &'static str {
        match self {
            Self::Cn => "https://api.io.mi.com",
            Self::De => "https://de.api.io.mi.com",
            Self::Sg => "https://sg.api.io.mi.com",
            Self::Us => "https://us.api.io.mi.com",
            Self::Ru => "https://ru.api.io.mi.com",
            Self::I2 => "https://in.api.io.mi.com",
        }
    }
}

#[derive(Clone, Serialize, Deserialize, ZeroizeOnDrop)]
pub(crate) struct Session {
    #[zeroize(skip)]
    pub(crate) region: Region,
    pub(crate) user_id: String,
    pub(crate) service_token: String,
    pub(crate) security: String,
    pub(crate) cuser: Option<String>,
    pass: Option<String>,
    device: String,
}

#[cfg(test)]
impl Session {
    pub(crate) fn fixture() -> Self {
        Self {
            region: Region::Cn,
            user_id: "42".into(),
            service_token: "fixture-initial".into(),
            security: "CAgICAgICAgICAgICAgICA==".into(),
            cuser: Some("fixture-account".into()),
            pass: Some("fixture-pass".into()),
            device: "fixture-device".into(),
        }
    }
}

pub(crate) struct Challenge {
    poll: Url,
    pub(crate) png: Vec<u8>,
    device: String,
    region: Region,
    pub(crate) lifetime: Duration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Error {
    Transport,
    InvalidResponse,
    Denied,
    VerificationRequired,
    RateLimited,
}

#[derive(Clone)]
pub(crate) struct AccountApi {
    entry: Url,
}

impl Default for AccountApi {
    fn default() -> Self {
        Self {
            entry: Url::parse("https://account.xiaomi.com/").expect("account origin"),
        }
    }
}

impl AccountApi {
    #[cfg(test)]
    pub(crate) fn fixture(entry: Url) -> Self {
        assert!(entry.scheme() == "http" && entry.host_str() == Some("127.0.0.1"));
        Self { entry }
    }

    pub(crate) async fn start(&self, client: &Client, region: Region) -> Result<Challenge, Error> {
        let device = private::random::<8>()
            .map_err(|_| Error::Transport)?
            .iter()
            .fold(String::new(), |mut out, byte| {
                let _ = write!(out, "{byte:02x}");
                out
            });
        let target = self
            .entry
            .join("/longPolling/loginUrl")
            .map_err(|_| Error::InvalidResponse)?;
        let response = client
            .get(target)
            .query(&[
                ("sid", "xiaomiio"),
                ("_qrsize", "240"),
                (
                    "_dc",
                    &SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis()
                        .to_string(),
                ),
            ])
            .header(header::COOKIE, format!("deviceId={device}; uLocale=zh_CN"))
            .send()
            .await
            .map_err(|_| Error::Transport)?;
        let raw = bounded(response, 32 * 1024).await?;
        #[derive(Deserialize)]
        struct Start {
            code: i32,
            qr: Option<String>,
            lp: Option<String>,
            timeout: Option<u64>,
        }
        let meta: Start = parse(&raw)?;
        if meta.code != 0 {
            tracing::warn!(
                upstream_step = "qr_start",
                provider_code = meta.code,
                "Xiaomi rejected QR creation"
            );
            return Err(Error::Denied);
        }
        let qr = self.target(meta.qr.as_deref(), Target::Qr)?;
        let poll = self.target(meta.lp.as_deref(), Target::Poll)?;
        let response = client.get(qr).send().await.map_err(|_| Error::Transport)?;
        let png = bounded(response, 128 * 1024).await?;
        if !png.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err(Error::InvalidResponse);
        }
        Ok(Challenge {
            poll,
            png: png.to_vec(),
            device,
            region,
            lifetime: Duration::from_secs(meta.timeout.unwrap_or(180).clamp(1, 300)),
        })
    }

    pub(crate) async fn poll(
        &self,
        client: &Client,
        challenge: &Challenge,
        remaining: Duration,
    ) -> Result<Option<Session>, Error> {
        let response = client
            .get(challenge.poll.clone())
            .timeout(remaining)
            .header(
                header::COOKIE,
                format!("deviceId={}; uLocale=zh_CN", challenge.device),
            )
            .send()
            .await;
        let response = match response {
            Ok(response) => response,
            Err(error) if error.is_timeout() => return Ok(None),
            Err(_) => return Err(Error::Transport),
        };
        let (payload, header_security, location, header_uid, header_pass) =
            ticket(response, "qr_poll").await?;
        if payload.verification() {
            tracing::warn!(
                upstream_step = "qr_poll",
                provider_code = payload.code,
                "Xiaomi requires additional verification"
            );
            return Err(Error::VerificationRequired);
        }
        match payload.code {
            0 => (),
            70016..=70021 => return Ok(None),
            code => {
                tracing::warn!(
                    upstream_step = "qr_poll",
                    provider_code = code,
                    "Xiaomi rejected QR approval"
                );
                return Err(Error::Denied);
            }
        }
        let security = payload
            .ssecurity
            .clone()
            .or(header_security)
            .filter(|value| key_valid(value))
            .ok_or(Error::InvalidResponse)?;
        let user_id = payload
            .user_id
            .as_ref()
            .map(Id::text)
            .filter(|value| valid_id(value))
            .ok_or(Error::InvalidResponse)?;
        let url = self.target(
            payload.location.as_deref().or(location.as_deref()),
            Target::Ticket,
        )?;
        let service_token = self.exchange(client, url, &challenge.device).await?;
        let cuser = payload
            .cuser
            .clone()
            .or(header_uid)
            .filter(|value| cookie_valid(value));
        let pass = payload
            .pass
            .clone()
            .or(header_pass)
            .filter(|value| cookie_valid(value));
        Ok(Some(Session {
            region: challenge.region,
            user_id,
            service_token,
            security,
            cuser,
            pass,
            device: challenge.device.clone(),
        }))
    }

    pub(crate) async fn renew(&self, client: &Client, current: Session) -> Result<Session, Error> {
        let pass = current
            .pass
            .as_deref()
            .filter(|value| cookie_valid(value))
            .ok_or(Error::Denied)?;
        if !valid_id(&current.user_id) || !cookie_valid(&current.device) {
            return Err(Error::Denied);
        }
        let cookie = Zeroizing::new(format!(
            "userId={}; deviceId={}; passToken={pass}",
            current.user_id, current.device
        ));
        let mut header_value = header::HeaderValue::from_str(&cookie).map_err(|_| Error::Denied)?;
        header_value.set_sensitive(true);
        let url = self
            .entry
            .join("/pass/serviceLogin")
            .map_err(|_| Error::InvalidResponse)?;
        let response = client
            .get(url)
            .query(&[("sid", "xiaomiio"), ("_json", "true")])
            .header(header::COOKIE, header_value)
            .send()
            .await
            .map_err(|_| Error::Transport)?;
        let (payload, header_security, location, _, _) =
            ticket(response, "session_renewal").await?;
        if payload.verification() {
            return Err(Error::VerificationRequired);
        }
        if payload.code != 0
            || payload
                .user_id
                .as_ref()
                .is_some_and(|id| id.text() != current.user_id)
        {
            return Err(Error::Denied);
        }
        let url = self.target(
            payload.location.as_deref().or(location.as_deref()),
            Target::Ticket,
        )?;
        let service_token = self.exchange(client, url, &current.device).await?;
        let mut new = current;
        if let Some(security) = payload.ssecurity.clone().or(header_security) {
            if !key_valid(&security) {
                return Err(Error::InvalidResponse);
            }
            new.security = security;
        }
        if let Some(pass) = payload.pass.as_ref().filter(|value| cookie_valid(value)) {
            new.pass = Some(pass.clone());
        }
        new.service_token = service_token;
        Ok(new)
    }

    async fn exchange(&self, client: &Client, url: Url, device: &str) -> Result<String, Error> {
        let response = client
            .get(url)
            .header(header::COOKIE, format!("deviceId={device}; uLocale=zh_CN"))
            .send()
            .await
            .map_err(|_| Error::Transport)?;
        if !response.status().is_success() && !response.status().is_redirection() {
            report_http_failure("ticket_exchange", response.status());
            classify(response.status())?;
        }
        for item in response.headers().get_all(header::SET_COOKIE) {
            let Ok(value) = item.to_str() else {
                continue;
            };
            if let Some(token) = value
                .split(';')
                .next()
                .and_then(|pair| pair.trim().strip_prefix("serviceToken="))
                && cookie_valid(token)
            {
                return Ok(token.to_owned());
            }
        }
        // Accept the token only from the validated STS origin; never follow its redirect.
        Err(Error::InvalidResponse)
    }

    fn target(&self, target: Option<&str>, kind: Target) -> Result<Url, Error> {
        let url = self
            .entry
            .join(target.ok_or(Error::InvalidResponse)?)
            .map_err(|_| Error::InvalidResponse)?;
        let host = url.host_str().ok_or(Error::InvalidResponse)?;
        if !url.username().is_empty() || url.password().is_some() || url.fragment().is_some() {
            return Err(Error::InvalidResponse);
        }
        if cfg!(test)
            && self.entry.scheme() == "http"
            && self.entry.host_str() == Some("127.0.0.1")
            && url.origin() == self.entry.origin()
        {
            return Ok(url);
        }
        if url.scheme() != "https" || url.port().is_some() {
            return Err(Error::InvalidResponse);
        }
        let account = host == "account.xiaomi.com" || host.ends_with(".account.xiaomi.com");
        let allowed = match kind {
            Target::Qr => account && url.path() == "/pass/qr/login",
            Target::Poll => {
                (host == "lp.account.xiaomi.com" || host.ends_with(".lp.account.xiaomi.com"))
                    && url.path() == "/lp/s"
            }
            Target::Ticket => {
                ["sts.api.io.mi.com", "api.io.mi.com"].contains(&host)
                    && matches!(url.path(), "/sts" | "/app/sts")
            }
        };
        if allowed {
            Ok(url)
        } else {
            Err(Error::InvalidResponse)
        }
    }
}

#[derive(Clone, Copy)]
enum Target {
    Qr,
    Poll,
    Ticket,
}

#[derive(Deserialize, ZeroizeOnDrop)]
struct Ticket {
    code: i32,
    #[serde(rename = "userId")]
    #[zeroize(skip)]
    user_id: Option<Id>,
    #[serde(rename = "cUserId")]
    cuser: Option<String>,
    #[serde(rename = "passToken")]
    pass: Option<String>,
    ssecurity: Option<String>,
    location: Option<String>,
    #[serde(rename = "notificationUrl")]
    verification: Option<String>,
    #[serde(rename = "captchaUrl")]
    captcha: Option<String>,
}
impl Ticket {
    fn verification(&self) -> bool {
        self.verification
            .as_ref()
            .is_some_and(|url| !url.is_empty())
            || self.captcha.as_ref().is_some_and(|url| !url.is_empty())
    }
}
#[derive(Deserialize)]
#[serde(untagged)]
enum Id {
    Text(String),
    Numeric(u64),
}
impl Id {
    fn text(&self) -> String {
        match self {
            Self::Text(text) => text.clone(),
            Self::Numeric(number) => number.to_string(),
        }
    }
}

struct TicketHeaders {
    security: Option<String>,
    location: Option<String>,
    cuser: Option<String>,
    pass: Option<String>,
}

type RawTicket = (
    Ticket,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);
async fn ticket(response: Response, step: &'static str) -> Result<RawTicket, Error> {
    if response.status() != StatusCode::OK {
        report_http_failure(step, response.status());
    }
    let get = |name: &str| {
        response
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .filter(|value| value.len() <= 16 * 1024)
            .map(str::to_owned)
    };
    let headers = TicketHeaders {
        security: get("extension-pragma"),
        location: get("location"),
        cuser: get("cuserid"),
        pass: get("passtoken"),
    };
    let security = headers
        .security
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|raw| raw["ssecurity"].as_str().map(str::to_owned));
    let body = bounded(response, 32 * 1024).await?;
    let payload = parse(&body)?;
    Ok((
        payload,
        security,
        headers.location,
        headers.cuser,
        headers.pass,
    ))
}

fn parse<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, Error> {
    serde_json::from_slice(bytes.strip_prefix(b"&&&START&&&").unwrap_or(bytes))
        .map_err(|_| Error::InvalidResponse)
}

fn report_http_failure(step: &'static str, status: StatusCode) {
    tracing::warn!(
        upstream_step = step,
        upstream_status = status.as_u16(),
        "Xiaomi account request failed"
    );
}

fn classify(status: StatusCode) -> Result<(), Error> {
    match status {
        StatusCode::OK => Ok(()),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(Error::Denied),
        StatusCode::TOO_MANY_REQUESTS => Err(Error::RateLimited),
        _ => Err(Error::Transport),
    }
}

pub(crate) async fn bounded(
    mut response: Response,
    limit: usize,
) -> Result<Zeroizing<Vec<u8>>, Error> {
    classify(response.status())?;
    if response
        .content_length()
        .is_some_and(|size| size > limit as u64)
    {
        return Err(Error::InvalidResponse);
    }
    let mut body = Zeroizing::new(Vec::new());
    while let Some(chunk) = response.chunk().await.map_err(|_| Error::Transport)? {
        if chunk.len() > limit.saturating_sub(body.len()) {
            return Err(Error::InvalidResponse);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

pub(crate) fn key_valid(value: &str) -> bool {
    value.len() <= 128
        && STANDARD
            .decode(value)
            .is_ok_and(|key| matches!(key.len(), 16 | 24 | 32))
}
pub(crate) fn cookie_valid(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 8192
        && value
            .bytes()
            .all(|byte| byte.is_ascii_graphic() && !b";\\\",<>".contains(&byte))
}
fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 32 && id.bytes().all(|b| b.is_ascii_digit())
}
pub(crate) fn minute() -> u32 {
    (SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 60) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_cross_origin_tickets_and_unexpected_paths() {
        let api = AccountApi::default();
        for target in [
            "https://sts.api.io.mi.com.attacker.invalid/sts",
            "https://account.xiaomi.com/sts",
            "http://sts.api.io.mi.com/sts",
            "https://attacker@sts.api.io.mi.com/sts",
            "https://sts.api.io.mi.com/api",
            "https://sts.api.io.mi.com:8080/sts",
        ] {
            assert!(api.target(Some(target), Target::Ticket).is_err());
        }
        assert!(
            api.target(
                Some("https://sts.api.io.mi.com/sts?ticket=fixture"),
                Target::Ticket
            )
            .is_ok()
        );
        assert!(
            api.target(
                Some("https://c3.lp.account.xiaomi.com/lp/s?fixture=1"),
                Target::Poll
            )
            .is_ok()
        );
        assert!(!cookie_valid("foo; cookie=bar"));
    }
}
