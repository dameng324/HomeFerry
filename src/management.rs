use std::{
    collections::VecDeque,
    net::SocketAddrV4,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Request, State},
    http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::post,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use zeroize::{ZeroizeOnDrop, Zeroizing};

const LOGIN: &str = "/api/management/login";
const LOGOUT: &str = "/api/management/logout";
const MAX_SESSIONS: usize = 16;
const SESSION_TTL: Duration = Duration::from_secs(30 * 24 * 60 * 60);

#[derive(Clone)]
pub(crate) struct Site {
    authority: String,
    origin: String,
}

impl Site {
    pub(crate) fn new(address: SocketAddrV4) -> Self {
        let authority = if address.port() == 80 {
            address.ip().to_string()
        } else {
            address.to_string()
        };
        let origin = format!("http://{authority}");
        Self { authority, origin }
    }

    #[cfg(test)]
    pub(crate) fn loopback(port: u16) -> Self {
        Self::new(SocketAddrV4::new(std::net::Ipv4Addr::LOCALHOST, port))
    }

    pub(crate) fn accepts(&self, request: &Request) -> bool {
        let headers = request.headers();
        single_header(headers, header::HOST) == Some(self.authority.as_bytes())
            && (matches!(
                *request.method(),
                Method::GET | Method::HEAD | Method::OPTIONS
            ) || single_header(headers, header::ORIGIN) == Some(self.origin.as_bytes()))
    }
}

pub(crate) struct Admin(Zeroizing<[u8; 32]>);

impl Admin {
    pub(crate) fn new(user: &str, password: &str) -> Self {
        Self(Zeroizing::new(login_digest(user, password)))
    }

    fn authenticates(&self, credentials: &Login) -> bool {
        let submitted = Zeroizing::new(login_digest(&credentials.user, &credentials.password));
        bool::from(self.0.ct_eq(submitted.as_ref()))
    }
}

fn login_digest(user: &str, password: &str) -> [u8; 32] {
    Sha256::new()
        .chain_update((user.len() as u64).to_be_bytes())
        .chain_update(user)
        .chain_update(password)
        .finalize()
        .into()
}

struct Access {
    site: Site,
    admin: Admin,
    sessions: Mutex<VecDeque<Session>>,
}

struct Session {
    digest: [u8; 32],
    expires: Instant,
}

#[derive(Deserialize, ZeroizeOnDrop)]
struct Login {
    user: String,
    password: String,
}

#[derive(Serialize)]
struct Token {
    token: String,
}

pub(crate) fn with_login(app: Router, site: Site, admin: Admin) -> Router {
    let access = Arc::new(Access {
        site,
        admin,
        sessions: Mutex::default(),
    });
    let auth = Router::new()
        .route(LOGIN, post(login).layer(DefaultBodyLimit::max(2048)))
        .route(LOGOUT, post(logout))
        .with_state(Arc::clone(&access));
    app.merge(auth)
        .layer(middleware::from_fn_with_state(access, authorize))
}

async fn authorize(State(access): State<Arc<Access>>, request: Request, next: Next) -> Response {
    if !access.site.accepts(&request) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let public = match *request.method() {
        Method::GET | Method::HEAD => matches!(
            request.uri().path(),
            "/" | "/ui-assets/app.js" | "/ui-assets/app.css" | "/favicon.ico"
        ),
        Method::POST => request.uri().path() == LOGIN,
        _ => false,
    };
    if !public && !access.has_session(request.headers()) {
        return (
            StatusCode::UNAUTHORIZED,
            [
                (
                    header::WWW_AUTHENTICATE,
                    HeaderValue::from_static("Bearer realm=\"HomeFerry\""),
                ),
                (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
            ],
        )
            .into_response();
    }
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

impl Access {
    fn has_session(&self, headers: &HeaderMap) -> bool {
        let Some(digest) = token_digest(headers) else {
            return false;
        };
        let Ok(mut sessions) = self.sessions.lock() else {
            return false;
        };
        let now = Instant::now();
        sessions.retain(|session| session.expires > now);
        sessions
            .iter()
            .any(|session| bool::from(session.digest.ct_eq(&digest)))
    }
}

async fn login(
    State(access): State<Arc<Access>>,
    Json(credentials): Json<Login>,
) -> Result<Json<Token>, StatusCode> {
    if !access.admin.authenticates(&credentials) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let random = Zeroizing::new(
        crate::private::random::<32>().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    );
    let token = URL_SAFE_NO_PAD.encode(random.as_slice());
    let mut sessions = access
        .sessions
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let now = Instant::now();
    sessions.retain(|session| session.expires > now);
    if sessions.len() == MAX_SESSIONS {
        sessions.pop_front();
    }
    sessions.push_back(Session {
        digest: Sha256::digest(token.as_bytes()).into(),
        expires: now + SESSION_TTL,
    });
    Ok(Json(Token { token }))
}

async fn logout(
    State(access): State<Arc<Access>>,
    headers: HeaderMap,
) -> Result<StatusCode, StatusCode> {
    let digest = token_digest(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    access
        .sessions
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .retain(|session| !bool::from(session.digest.ct_eq(&digest)));
    Ok(StatusCode::NO_CONTENT)
}

fn token_digest(headers: &HeaderMap) -> Option<[u8; 32]> {
    let value = single_header(headers, header::AUTHORIZATION)?;
    if value.len() != 7 + 43 || !value[..7].eq_ignore_ascii_case(b"Bearer ") {
        return None;
    }
    Some(Sha256::digest(&value[7..]).into())
}

fn single_header(headers: &HeaderMap, name: HeaderName) -> Option<&[u8]> {
    let mut values = headers.get_all(name).into_iter();
    let value = values.next()?;
    if values.next().is_some() {
        return None;
    }
    Some(value.as_bytes())
}

#[cfg(test)]
mod tests {
    use axum::body::{Body, to_bytes};
    use tower::ServiceExt;

    use super::*;

    #[tokio::test]
    async fn session_guards_management_and_can_be_revoked() {
        const HOST: &str = "192.168.1.50:8090";
        const ORIGIN: &str = "http://192.168.1.50:8090";
        let site = Site::new(HOST.parse().unwrap());
        let app = with_login(
            crate::http::router()
                .merge(Router::new().route("/change", post(|| async { StatusCode::NO_CONTENT }))),
            site,
            Admin::new("admin", "test-only-password"),
        );
        let send =
            |method, path, host, origin: Option<&str>, token: Option<&str>, body: &'static str| {
                let mut request = Request::builder()
                    .method(method)
                    .uri(path)
                    .header(header::HOST, host)
                    .header(header::CONTENT_TYPE, "application/json");
                if let Some(origin) = origin {
                    request = request.header(header::ORIGIN, origin);
                }
                if let Some(token) = token {
                    request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
                }
                app.clone().oneshot(request.body(Body::from(body)).unwrap())
            };
        let response = send(Method::GET, "/healthz", HOST, None, None, "")
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert!(
            response.headers()[header::WWW_AUTHENTICATE]
                .as_bytes()
                .starts_with(b"Bearer ")
        );
        let valid = r#"{"user":"admin","password":"test-only-password"}"#;
        let wrong = r#"{"user":"admin","password":"wrong"}"#;
        assert_eq!(
            send(Method::POST, LOGIN, HOST, Some(ORIGIN), None, wrong)
                .await
                .unwrap()
                .status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            send(
                Method::POST,
                LOGIN,
                HOST,
                Some("http://wrong.test"),
                None,
                valid
            )
            .await
            .unwrap()
            .status(),
            StatusCode::FORBIDDEN
        );
        let response = send(Method::POST, LOGIN, HOST, Some(ORIGIN), None, valid)
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
        let body: serde_json::Value =
            serde_json::from_slice(&to_bytes(response.into_body(), 1024).await.unwrap()).unwrap();
        let token = body["token"].as_str().unwrap();
        assert_eq!(
            send(Method::GET, "/healthz", HOST, None, Some(token), "")
                .await
                .unwrap()
                .status(),
            StatusCode::OK
        );
        assert_eq!(
            send(
                Method::GET,
                "/healthz",
                "wrong.test:8090",
                None,
                Some(token),
                ""
            )
            .await
            .unwrap()
            .status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            send(Method::POST, "/change", HOST, None, Some(token), "")
                .await
                .unwrap()
                .status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            send(Method::POST, "/change", HOST, Some(ORIGIN), Some(token), "")
                .await
                .unwrap()
                .status(),
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            send(Method::POST, LOGOUT, HOST, Some(ORIGIN), Some(token), "")
                .await
                .unwrap()
                .status(),
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            send(Method::GET, "/healthz", HOST, None, Some(token), "")
                .await
                .unwrap()
                .status(),
            StatusCode::UNAUTHORIZED
        );
    }
}
