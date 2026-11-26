use axum::{
    Json, Router,
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Serialize;

use crate::hap;

const HTML: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/dashboard.html"));
const JS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/dashboard.js"));
const CSS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/dashboard.css"));

#[derive(Clone)]
pub(crate) struct Settings {
    pub(crate) port: u16,
    pub(crate) hap: Option<hap::StatusReader>,
}

pub(crate) fn bundled() -> bool {
    !HTML.is_empty()
}

pub(crate) fn router(config: Settings) -> Router {
    Router::new()
        .route("/", get(index))
        .route(
            "/ui-assets/app.js",
            get(|| async { asset("text/javascript; charset=utf-8", JS) }),
        )
        .route(
            "/ui-assets/app.css",
            get(|| async { asset("text/css; charset=utf-8", CSS) }),
        )
        .route("/favicon.ico", get(|| async { StatusCode::NO_CONTENT }))
        .route("/api/management/status", get(status))
        .route("/api/management/hap/setup-qr", post(setup_qr))
        .route("/api/management/hap/refresh", post(refresh_hap))
        .route(
            "/api/management/hap/reset-pairings",
            post(reset_hap_pairings),
        )
        .route_layer(middleware::from_fn_with_state(config.clone(), protect))
        .with_state(config)
}

pub(crate) fn authority(port: u16) -> String {
    if port == 80 {
        "127.0.0.1".into()
    } else {
        format!("127.0.0.1:{port}")
    }
}

async fn protect(State(settings): State<Settings>, request: Request, next: Next) -> Response {
    let allowed = authority(settings.port);
    if request
        .headers()
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        != Some(allowed.as_str())
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    if request.method() == axum::http::Method::POST
        && request
            .headers()
            .get(header::ORIGIN)
            .and_then(|value| value.to_str().ok())
            != Some(format!("http://{allowed}").as_str())
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    for (name, value) in [
        (header::CACHE_CONTROL, "no-store"),
        (header::REFERRER_POLICY, "same-origin"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::X_FRAME_OPTIONS, "DENY"),
        (
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; img-src 'self' blob:; base-uri 'none'; frame-ancestors 'none'",
        ),
    ] {
        headers.insert(name, HeaderValue::from_static(value));
    }
    response
}

async fn index() -> Response {
    if bundled() {
        asset("text/html; charset=utf-8", HTML)
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
         "<!doctype html><title>HomeFerry</title><h1>Dashboard was not built</h1><p>Run <code>npm ci --prefix web</code> and <code>npm run build --prefix web</code>, then rebuild HomeFerry.</p><p><a href='/api/miot/auth'>Authorization diagnostics</a> · <a href='/healthz'>Health</a></p>").into_response()
    }
}

fn asset(content_type: &'static str, data: &'static [u8]) -> Response {
    if data.is_empty() {
        return StatusCode::NOT_FOUND.into_response();
    }
    ([(header::CONTENT_TYPE, content_type)], data).into_response()
}

#[derive(Serialize)]
struct Status {
    version: &'static str,
    hap: Option<hap::Status>,
}

async fn status(State(config): State<Settings>) -> Json<Status> {
    Json(Status {
        version: env!("CARGO_PKG_VERSION"),
        hap: config.hap.and_then(|reader| reader.status()),
    })
}

async fn setup_qr(State(config): State<Settings>) -> Response {
    match config.hap.as_ref().map(hap::StatusReader::setup_qr) {
        Some(Ok(Some(png))) => ([(header::CONTENT_TYPE, "image/png")], png).into_response(),
        Some(Err(_)) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn refresh_hap(
    State(config): State<Settings>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let reader = config.hap.ok_or(StatusCode::NOT_FOUND)?;
    let revision = reader
        .refresh()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(serde_json::json!({"revision":revision})))
}

#[derive(serde::Deserialize)]
struct ResetPairings {
    confirm: bool,
}

async fn reset_hap_pairings(
    State(config): State<Settings>,
    Json(request): Json<ResetPairings>,
) -> Result<StatusCode, StatusCode> {
    if !request.confirm {
        return Err(StatusCode::BAD_REQUEST);
    }
    let reader = config.hap.ok_or(StatusCode::NOT_FOUND)?;
    reader
        .reset_pairings()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use tower::ServiceExt;

    use super::*;

    #[tokio::test]
    async fn reports_unconfigured_status_and_rejects_untrusted_host() {
        let app = router(Settings {
            port: 8080,
            hap: None,
        });
        let send = |host: &'static str, path: &'static str| {
            app.clone().oneshot(
                Request::get(path)
                    .header(header::HOST, host)
                    .body(Body::empty())
                    .unwrap(),
            )
        };
        let denied = send("other.example:8080", "/api/management/status")
            .await
            .unwrap();
        assert_eq!(denied.status(), StatusCode::FORBIDDEN);
        let result = send("127.0.0.1:8080", "/api/management/status")
            .await
            .unwrap();
        assert_eq!(result.headers()[header::CACHE_CONTROL], "no-store");
        let status: serde_json::Value =
            serde_json::from_slice(&to_bytes(result.into_body(), 2048).await.unwrap()).unwrap();
        assert!(status["hap"].is_null());
        let index = send("127.0.0.1:8080", "/").await.unwrap();
        assert_eq!(
            index.status(),
            if bundled() {
                StatusCode::OK
            } else {
                StatusCode::SERVICE_UNAVAILABLE
            }
        );
    }
}
