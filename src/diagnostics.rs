use std::{
    error::Error,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use axum::{
    extract::Request,
    http::{HeaderName, HeaderValue, Method},
    middleware::Next,
    response::Response,
};
use tracing::Instrument;
use tracing_appender::{
    non_blocking::{NonBlockingBuilder, WorkerGuard},
    rolling::{Builder, Rotation},
};
use tracing_subscriber::{
    EnvFilter, Layer, filter::filter_fn, layer::SubscriberExt, util::SubscriberInitExt,
};

use crate::private;

const REQUEST_HEADER: HeaderName = HeaderName::from_static("x-homeferry-request-id");
static SEQUENCE: AtomicU64 = AtomicU64::new(1);

pub(crate) fn init(state: &Path) -> Result<WorkerGuard, Box<dyn Error + Send + Sync>> {
    private::directory(state).map_err(|error| {
        format!("Cannot initialize HOMEFERRY_STATE_DIR ({error}). Check that the path and its parent exist as needed and the service can write to this private directory.")
    })?;
    let directory = state.join("logs");
    private::directory(&directory).map_err(|error| {
        format!("Cannot initialize logs under HOMEFERRY_STATE_DIR ({error}). Check ownership and permissions on the logs directory.")
    })?;
    let rolling = Builder::new()
        .rotation(Rotation::DAILY)
        .filename_prefix("homeferry")
        .filename_suffix("log")
        .max_log_files(7)
        .build(directory)
        .map_err(|_| "Cannot open the rolling log under HOMEFERRY_STATE_DIR/logs. Check write permissions and available disk space.")?;
    let (writer, guard) = NonBlockingBuilder::default()
        .buffered_lines_limit(2048)
        .lossy(true)
        .finish(rolling);
    let levels = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let console = tracing_subscriber::fmt::layer()
        .with_ansi(false)
        .with_filter(filter_fn(application));
    let file = tracing_subscriber::fmt::layer()
        .with_ansi(false)
        .with_writer(writer)
        .with_filter(filter_fn(application));
    tracing_subscriber::registry()
        .with(levels)
        .with(console)
        .with(file)
        .try_init()?;
    Ok(guard)
}

fn application(metadata: &tracing::Metadata<'_>) -> bool {
    let target = metadata.target();
    target == "homeferry" || target.starts_with("homeferry::")
}

pub(crate) async fn management(request: Request, next: Next) -> Response {
    let Some(operation) = operation(request.method(), request.uri().path()) else {
        return next.run(request).await;
    };
    let id = format!(
        "{:x}-{:x}",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    );
    let start = Instant::now();
    let mutation = request.method() == Method::POST;
    let span = tracing::info_span!("management", request_id = %id, operation);
    async move {
        let mut response = next.run(request).await;
        let status = response.status().as_u16();
        if status >= 400 {
            let headers = response.headers_mut();
            headers.insert("x-homeferry-operation", HeaderValue::from_static(operation));
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            if let Ok(value) = HeaderValue::from_str(&timestamp.to_string()) {
                headers.insert("x-homeferry-failure-time", value);
            }
        }
        let duration_ms = start.elapsed().as_millis() as u64;
        if status >= 400 {
            tracing::warn!(status, duration_ms, "management request failed");
        } else if mutation
            && !matches!(
                operation,
                "xiaomi_qr_poll" | "switch_power" | "switch_state" | "device_power" | "light_state"
            )
        {
            tracing::info!(status, duration_ms, "management request finished");
        } else {
            tracing::debug!(status, duration_ms, "management status read");
        }
        if let Ok(value) = HeaderValue::from_str(&id) {
            response.headers_mut().insert(REQUEST_HEADER, value);
        }
        response
    }
    .instrument(span)
    .await
}

fn operation(method: &Method, path: &str) -> Option<&'static str> {
    match (method, path) {
        (&Method::POST, "/api/miot/auth/qr/start") => Some("xiaomi_qr_start"),
        (&Method::POST, "/api/miot/auth/qr/poll") => Some("xiaomi_qr_poll"),
        (&Method::GET, "/api/miot/auth/qr/image") => Some("xiaomi_qr_image"),
        (&Method::POST, "/api/miot/auth/refresh") => Some("xiaomi_refresh"),
        (&Method::POST, "/api/miot/auth/unlink") => Some("xiaomi_unlink"),
        (&Method::GET, "/api/miot/auth/status") => Some("xiaomi_status"),
        (&Method::POST, "/api/miot/inventory/refresh" | "/api/miot/inventory/view") => {
            Some("inventory_refresh")
        }
        (&Method::POST, "/api/miot/inventory/select" | "/api/miot/inventory/selection") => {
            Some("inventory_selection")
        }
        (&Method::GET, "/api/miot/inventory" | "/api/miot/inventory/selection") => {
            Some("inventory_status")
        }
        (&Method::POST, "/api/miot/controls/power") => Some("device_power"),
        (&Method::POST, "/api/miot/appliances/write") => Some("appliance_write"),
        (&Method::POST, "/api/miot/air-conditioners/state") => Some("climate_state"),
        (&Method::POST, "/api/miot/air-conditioners/write") => Some("climate_write"),
        (&Method::POST, "/api/miot/airers/state") => Some("airer_state"),
        (&Method::POST, "/api/miot/airers/write") => Some("airer_write"),
        (&Method::POST, "/api/miot/bath-heaters/state") => Some("bath_light_state"),
        (&Method::POST, "/api/miot/bath-heaters/write") => Some("bath_light_write"),
        (&Method::POST, "/api/miot/lights/state") => Some("light_state"),
        (&Method::POST, "/api/miot/lights/write") => Some("light_write"),
        (&Method::POST, "/api/miot/switches/power") => Some("switch_power"),
        (&Method::POST, "/api/miot/switches/state") => Some("switch_state"),
        (&Method::POST, "/api/miot/switches/write") => Some("switch_write"),
        (&Method::GET, "/api/management/status") => Some("dashboard_status"),
        (&Method::POST, "/api/management/hap/setup-qr") => Some("homekit_setup_qr"),
        (&Method::POST, "/api/management/hap/refresh") => Some("homekit_refresh"),
        (&Method::POST, "/api/management/hap/reset-pairings") => Some("homekit_reset_pairings"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use axum::{Router, body::Body, http::StatusCode, middleware, routing::get};
    use tower::ServiceExt;

    use super::*;

    #[tokio::test]
    async fn request_tracking_is_allowlisted_and_ignores_query_text() {
        let app = Router::new()
            .route(
                "/api/miot/auth/status",
                get(|| async { StatusCode::BAD_REQUEST }),
            )
            .layer(middleware::from_fn(management));
        let response = app
            .clone()
            .oneshot(
                Request::get("/api/miot/auth/status?fixture-secret=fixture-state")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let id = response.headers()[REQUEST_HEADER].to_str().unwrap();
        assert!(!id.contains("fixture"));
        assert_eq!(id.split('-').count(), 2);
        assert_eq!(response.headers()["x-homeferry-operation"], "xiaomi_status");
        assert!(
            response.headers()["x-homeferry-failure-time"]
                .to_str()
                .unwrap()
                .parse::<u64>()
                .is_ok()
        );
        let hidden = app
            .oneshot(
                Request::get("/not-allowed-fixture")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert!(!hidden.headers().contains_key(REQUEST_HEADER));
    }
}
