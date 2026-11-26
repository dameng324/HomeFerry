use std::{
    io,
    path::Path,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use redb::{Database, ReadableDatabase, ReadableTable, TableDefinition};
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use tokio::sync::{Mutex, OwnedMutexGuard};
use tracing::Instrument;

use crate::{inventory, mi_account, private};

mod control_routes;
mod devices;
mod inventory_routes;
mod qr;
pub(crate) use devices::{Devices, LiftAcknowledgement, ReadError};

const BASE: &str = "/api/miot/auth";
const COOKIE: &str = "hf_xiaomi_qr";
// Historical table name in xiaomi-session.redb. Keep the existing QR session and selections.
const TABLE: TableDefinition<&str, &[u8]> = TableDefinition::new("oauth_v1");

struct Inner {
    qr_api: mi_account::AccountApi,
    client: reqwest::Client,
    authority: String,
    origin: String,
    store: Arc<Database>,
    account: Mutex<Account>,
    operation: Arc<Mutex<()>>,
    cloud: inventory::Cloud,
    controls: control_routes::Catalog,
    bridge_specs: Arc<devices::BridgeSpecs>,
    lift_commands: tokio::sync::broadcast::Sender<LiftAcknowledgement>,
}

#[derive(Default)]
struct Account {
    credentials: Option<Credentials>,
    qr: Option<qr::Pending>,
    inventory: inventory_routes::Cache,
}

#[derive(Serialize, Deserialize)]
struct Credentials {
    link: [u8; 16],
    session: mi_account::Session,
}

pub(crate) struct Management {
    pub(crate) router: Router,
    pub(crate) devices: Devices,
}

impl Management {
    pub(crate) async fn drain(&self) -> io::Result<()> {
        let _guard = tokio::time::timeout(Duration::from_secs(40), self.devices.0.operation.lock())
            .await
            .map_err(|_| {
                io::Error::new(
                    io::ErrorKind::TimedOut,
                    "Xiaomi operation shutdown deadline exceeded",
                )
            })?;
        Ok(())
    }
}

pub(crate) fn management(port: u16, directory: &Path) -> io::Result<Management> {
    assemble(
        inventory::Cloud::default(),
        mi_account::AccountApi::default(),
        port,
        directory,
        Duration::from_secs(10),
    )
}

fn assemble(
    cloud: inventory::Cloud,
    qr_api: mi_account::AccountApi,
    port: u16,
    directory: &Path,
    timeout: Duration,
) -> io::Result<Management> {
    let store = Arc::new(private::database(directory, "xiaomi-session.redb")?);
    let tx = store.begin_read().map_err(storage_error)?;
    let credentials = match tx.open_table(TABLE) {
        Ok(table) => table
            .get("account")
            .map_err(storage_error)?
            .map(|bytes| serde_json::from_slice(bytes.value()).map_err(storage_error))
            .transpose()?,
        Err(redb::TableError::TableDoesNotExist(_)) => None,
        Err(error) => return Err(storage_error(error)),
    };
    drop(tx);
    let authority = crate::dashboard::authority(port);
    let origin = format!("http://{authority}");
    let inner = Arc::new(Inner {
        qr_api,
        controls: control_routes::Catalog::new(cloud.control_spec_endpoint()),
        bridge_specs: Arc::new(devices::BridgeSpecs::new(cloud.control_spec_endpoint())),
        lift_commands: tokio::sync::broadcast::channel(32).0,
        cloud,
        authority,
        origin,
        store,
        client: reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .timeout(timeout)
            .build()
            .map_err(|_| io::Error::other("cannot initialize Xiaomi HTTP client"))?,
        account: Mutex::new(Account {
            credentials,
            ..Default::default()
        }),
        operation: Arc::new(Mutex::new(())),
    });
    let router = Router::new()
        .route(BASE, get(|| async { Redirect::to("/#connection") }))
        .route(&format!("{BASE}/status"), get(status))
        .route(&format!("{BASE}/refresh"), post(refresh))
        .route(&format!("{BASE}/unlink"), post(unlink))
        .merge(qr::router())
        .merge(inventory_routes::router())
        .merge(devices::router())
        .merge(control_routes::router())
        .route_layer(middleware::from_fn_with_state(inner.clone(), protect))
        .with_state(inner.clone());
    Ok(Management {
        router,
        devices: Devices(inner),
    })
}

fn storage_error(_: impl Sized) -> io::Error {
    io::Error::other(
        "Cannot read saved Xiaomi credentials from xiaomi-session.redb in HOMEFERRY_STATE_DIR. Check database integrity and permissions.",
    )
}

async fn protect(
    State(inner): State<Arc<Inner>>,
    request: axum::extract::Request,
    next: Next,
) -> Response {
    let headers = request.headers();
    if headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        != Some(&inner.authority)
        || (request.method() == axum::http::Method::POST
            && headers
                .get(header::ORIGIN)
                .and_then(|value| value.to_str().ok())
                != Some(&inner.origin))
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    let page = matches!(request.uri().path(), BASE | inventory_routes::VIEW);
    let mut result = next.run(request).await;
    let headers = result.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static(if page { "same-origin" } else { "no-referrer" }),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'; frame-ancestors 'none'; base-uri 'none'"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    result
}

async fn status(State(inner): State<Arc<Inner>>, headers: HeaderMap) -> Json<serde_json::Value> {
    let account = inner.account.lock().await;
    let status = if account.credentials.is_some() {
        "authorized"
    } else if account
        .qr
        .as_ref()
        .is_some_and(|pending| pending.visible_to(&headers))
    {
        "authorizing"
    } else {
        "disconnected"
    };
    Json(serde_json::json!({"status": status}))
}

async fn refresh(State(inner): State<Arc<Inner>>) -> Result<StatusCode, StatusCode> {
    let operation = permit(&inner)?;
    complete(operation, async move { rotate(&inner).await }).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn rotate(inner: &Inner) -> Result<(), StatusCode> {
    qr::renew(inner).await
}

async fn unlink(State(inner): State<Arc<Inner>>) -> Result<Response, StatusCode> {
    let operation = permit(&inner)?;
    complete(operation, async move {
        save(&inner, None).await?;
        inner.account.lock().await.qr = None;
        Ok(())
    })
    .await?;
    let mut response = Redirect::to("/api/miot/auth/status").into_response();
    set_cookie(&mut response, "", 0)?;
    Ok(response)
}

fn permit(inner: &Inner) -> Result<OwnedMutexGuard<()>, StatusCode> {
    inner
        .operation
        .clone()
        .try_lock_owned()
        .map_err(|_| StatusCode::CONFLICT)
}

async fn complete<T: Send + 'static>(
    permit: OwnedMutexGuard<()>,
    work: impl Future<Output = Result<T, StatusCode>> + Send + 'static,
) -> Result<T, StatusCode> {
    tokio::spawn(
        async move {
            let _permit = permit;
            work.await
        }
        .in_current_span(),
    )
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
}

async fn access(inner: &Inner) -> Result<mi_account::Session, StatusCode> {
    inner
        .account
        .lock()
        .await
        .credentials
        .as_ref()
        .map(|credentials| credentials.session.clone())
        .ok_or(StatusCode::UNAUTHORIZED)
}

fn equal(a: &str, b: &str) -> bool {
    bool::from(a.as_bytes().ct_eq(b.as_bytes()))
}
fn nonce() -> Result<String, StatusCode> {
    private::random::<32>()
        .map(|bytes| URL_SAFE_NO_PAD.encode(bytes))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn set_cookie(response: &mut Response, value: &str, ttl: u64) -> Result<(), StatusCode> {
    let cookie = format!("{COOKIE}={value}; Path={BASE}; Max-Age={ttl}; HttpOnly; SameSite=Lax");
    response.headers_mut().insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    );
    Ok(())
}

async fn save(inner: &Inner, credentials: Option<Credentials>) -> Result<(), StatusCode> {
    let internal = StatusCode::INTERNAL_SERVER_ERROR;
    let store = Arc::clone(&inner.store);
    let credentials = tokio::task::spawn_blocking(move || {
        let tx = store.begin_write().map_err(|_| internal)?;
        {
            let mut table = tx.open_table(TABLE).map_err(|_| internal)?;
            match &credentials {
                Some(credentials) => {
                    let bytes = zeroize::Zeroizing::new(
                        serde_json::to_vec(credentials).map_err(|_| internal)?,
                    );
                    table
                        .insert("account", bytes.as_slice())
                        .map_err(|_| internal)?;
                }
                None => {
                    table.remove("account").map_err(|_| internal)?;
                }
            }
        }
        tx.commit().map_err(|_| internal)?;
        Ok::<_, StatusCode>(credentials)
    })
    .await
    .map_err(|_| internal)??;
    let mut account = inner.account.lock().await;
    if credentials.is_none() {
        account.inventory = Default::default();
    }
    account.credentials = credentials;
    Ok(())
}

#[cfg(test)]
mod qr_tests;
