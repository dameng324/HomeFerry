use std::{
    collections::BTreeSet,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use reqwest::{Client, StatusCode, header};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::json;
use zeroize::Zeroizing;

use super::model::{Builder, DevicePage, HomePage, MembershipPage, Snapshot};
use super::session_wire::Wire;
use crate::{
    mi_account::Session,
    miot::{Property, ResultRow},
};

const MAX_REQUESTS: usize = 32;
const MAX_BYTES: usize = 1024 * 1024;

#[derive(Default)]
pub(crate) struct Cloud {
    #[cfg(test)]
    fixture: Option<url::Url>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Error {
    Unauthorized,
    Forbidden,
    RateLimited(Option<Duration>),
    Unavailable,
    Incomplete,
    Limit,
}

impl Cloud {
    #[cfg(test)]
    pub(crate) fn session_fixture(fixture: url::Url) -> Self {
        assert!(fixture.scheme() == "http" && fixture.host_str() == Some("127.0.0.1"));
        Self {
            fixture: Some(fixture),
        }
    }

    pub(crate) fn control_spec_endpoint(&self) -> url::Url {
        #[cfg(test)]
        if let Some(url) = &self.fixture {
            return url.join("/spec").expect("fixture spec path");
        }
        crate::miot::SPEC_URL
            .parse()
            .expect("public MIoT instance URL")
    }

    fn request<'a>(&'a self, client: &'a Client, session: &'a Session) -> Request<'a> {
        #[allow(unused_mut)]
        let mut origin = session.region.origin();
        #[cfg(test)]
        if let Some(url) = &self.fixture {
            origin = url.as_str().trim_end_matches('/');
        }
        Request {
            client,
            session,
            origin,
            remaining: MAX_REQUESTS,
        }
    }

    pub(crate) async fn fetch(
        &self,
        client: &Client,
        session: &Session,
    ) -> Result<Snapshot, Error> {
        let mut request = self.request(client, session);
        let mut output = Builder::default();
        let home: HomePage = request.post("/app/v2/homeroom/gethome_merged", json!({"fg":true,"limit":300,"fetch_share":true,"fetch_share_dev":true,"fetch_cariot":true,"plat_form":0,"app_ver":7})).await?;
        let mut next = output.homes(home)?;
        output.set_account(&session.user_id)?;
        let mut cursors = BTreeSet::new();
        while let Some(cursor) = next_cursor(next.has_more, next.max_id, &mut cursors)? {
            let page: MembershipPage = request
                .post(
                    "/app/v2/homeroom/get_dev_room_page",
                    json!({"start_id":cursor,"limit":150}),
                )
                .await?;
            next = output.membership(page)?;
        }
        request.catalog(&[], &mut output).await?;
        let missing = output.missing();
        for ids in missing.chunks(150) {
            request.catalog(ids, &mut output).await?;
        }
        let fetched_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        output.finish(session.region.code().into(), fetched_at)
    }

    pub(crate) async fn read(
        &self,
        client: &Client,
        session: &Session,
        keys: &[Property],
    ) -> Result<Vec<ResultRow>, Error> {
        self.request(client, session)
            .post(
                "/app/miotspec/prop/get",
                json!({"datasource":1,"params":keys}),
            )
            .await
    }

    pub(crate) async fn action(
        &self,
        client: &Client,
        session: &Session,
        did: &str,
        siid: u16,
        aiid: u16,
    ) -> Result<(), Error> {
        #[derive(Deserialize)]
        struct Acknowledgement {
            did: String,
            siid: u16,
            aiid: u16,
            code: i32,
        }
        let reply: Acknowledgement = self
            .request(client, session)
            .post(
                "/app/miotspec/action",
                json!({"params":{"did":did,"siid":siid,"aiid":aiid,"in":[]}}),
            )
            .await?;
        if reply.did == did && reply.siid == siid && reply.aiid == aiid && reply.code == 0 {
            Ok(())
        } else {
            Err(Error::Incomplete)
        }
    }

    pub(crate) async fn write(
        &self,
        client: &Client,
        session: &Session,
        key: &Property,
        value: &serde_json::Value,
    ) -> Result<(), Error> {
        let rows: Vec<ResultRow> = self
            .request(client, session)
            .post(
                "/app/miotspec/prop/set",
                json!({"params":[{"did":key.did,"siid":key.siid,"piid":key.piid,"value":value}]}),
            )
            .await?;
        match rows.as_slice() {
            [row] if row.key == *key && row.code == 0 => Ok(()),
            [row] if row.key == *key => {
                tracing::debug!(provider_code = row.code, "Xiaomi declined property write");
                Err(Error::Incomplete)
            }
            _ => Err(Error::Incomplete),
        }
    }
}

struct Request<'a> {
    client: &'a Client,
    session: &'a Session,
    origin: &'a str,
    remaining: usize,
}

impl Request<'_> {
    async fn catalog(&mut self, dids: &[String], output: &mut Builder) -> Result<(), Error> {
        let mut cursors = BTreeSet::new();
        let mut cursor = None;
        loop {
            let mut input =
                json!({"limit":200,"get_split_device":true,"get_third_device":true,"dids":dids});
            if let Some(cursor) = cursor {
                input["start_did"] = json!(cursor);
            }
            let page: DevicePage = self.post("/app/v2/home/device_list_page", input).await?;
            let (has_more, next) = output.devices(page)?;
            cursor = next_cursor(has_more, next, &mut cursors)?;
            if cursor.is_none() {
                return Ok(());
            }
        }
    }

    async fn post<T: DeserializeOwned>(
        &mut self,
        endpoint: &'static str,
        data: serde_json::Value,
    ) -> Result<T, Error> {
        self.remaining = self.remaining.checked_sub(1).ok_or(Error::Limit)?;
        let json = Zeroizing::new(data.to_string());
        let (wire, form, cookie) = Wire::prepare(self.session, endpoint, &json)?;
        let mut response = self
            .client
            .post(format!("{}{endpoint}", self.origin))
            .form(form.as_slice())
            .header(header::COOKIE, cookie)
            .header("MIOT-ENCRYPT-ALGORITHM", "ENCRYPT-RC4")
            .header(header::ACCEPT_ENCODING, "identity")
            .header("MIOT-ACCEPT-ENCODING", "GZIP")
            .header("MIOT-REQUEST-PAGE", "none")
            .header("X-XIAOMI-PROTOCAL-FLAG-CLI", "PROTOCAL-HTTP2")
            .header(
                header::USER_AGENT,
                concat!("HomeFerry/", env!("CARGO_PKG_VERSION")),
            )
            .send()
            .await
            .map_err(|error| {
                tracing::warn!(
                    endpoint,
                    timeout = error.is_timeout(),
                    "Xiaomi cloud transport failed"
                );
                Error::Unavailable
            })?;
        let status = response.status();
        if status != StatusCode::OK {
            tracing::warn!(
                endpoint,
                upstream_status = status.as_u16(),
                "Xiaomi cloud HTTP error"
            );
        }
        match status {
            StatusCode::OK => (),
            StatusCode::UNAUTHORIZED => return Err(Error::Unauthorized),
            StatusCode::FORBIDDEN => return Err(Error::Forbidden),
            StatusCode::TOO_MANY_REQUESTS => {
                let delay = response
                    .headers()
                    .get(header::RETRY_AFTER)
                    .and_then(|value| value.to_str().ok())
                    .and_then(|value| {
                        value.parse().ok().map(Duration::from_secs).or_else(|| {
                            httpdate::parse_http_date(value)
                                .ok()
                                .and_then(|date| date.duration_since(SystemTime::now()).ok())
                        })
                    });
                return Err(Error::RateLimited(delay));
            }
            _ => return Err(Error::Unavailable),
        }
        if response
            .content_length()
            .is_some_and(|size| size > MAX_BYTES as u64)
        {
            return Err(Error::Limit);
        }
        let gzip = response
            .headers()
            .get("MIOT-CONTENT-ENCODING")
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.eq_ignore_ascii_case("gzip"));
        let mut bytes = Zeroizing::new(Vec::new());
        while let Some(chunk) = response.chunk().await.map_err(|_| Error::Unavailable)? {
            if bytes.len() + chunk.len() > MAX_BYTES {
                return Err(Error::Limit);
            }
            bytes.extend_from_slice(&chunk);
        }
        let bytes = wire.decode(&bytes, gzip, MAX_BYTES)?;
        #[derive(Deserialize)]
        struct Envelope<'a> {
            code: i32,
            #[serde(borrow)]
            result: Option<&'a serde_json::value::RawValue>,
        }
        let envelope: Envelope<'_> =
            serde_json::from_slice(&bytes).map_err(|_| Error::Incomplete)?;
        if envelope.code != 0 {
            tracing::warn!(
                endpoint,
                upstream_code = envelope.code,
                "Xiaomi rejected a cloud operation"
            );
            return Err(if matches!(envelope.code, 2 | 3 | 401) {
                Error::Unauthorized
            } else {
                Error::Unavailable
            });
        }
        let result = envelope.result.ok_or(Error::Incomplete)?;
        serde_json::from_str(result.get()).map_err(|_| Error::Incomplete)
    }
}

fn next_cursor(
    has_more: bool,
    cursor: Option<String>,
    seen: &mut BTreeSet<String>,
) -> Result<Option<String>, Error> {
    if !has_more {
        return Ok(None);
    }
    let cursor = cursor
        .filter(|value| {
            !value.is_empty() && value.len() <= 256 && !value.chars().any(char::is_control)
        })
        .ok_or(Error::Incomplete)?;
    if !seen.insert(cursor.clone()) {
        return Err(Error::Incomplete);
    }
    Ok(Some(cursor))
}
