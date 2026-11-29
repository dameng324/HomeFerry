use std::{
    collections::HashMap,
    io::Write as _,
    sync::atomic::{AtomicUsize, Ordering},
};

use axum::body::{Body, to_bytes};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::net::TcpListener;
use tower::ServiceExt;
use url::Url;

use rc4::{KeyInit, Rc4, StreamCipher};

use super::*;
use crate::miot;

const PORT: u16 = 8080;
const HOST: &str = "127.0.0.1:8080";
const ORIGIN: &str = "http://127.0.0.1:8080";

fn request(method: &str, path: &str) -> axum::http::request::Builder {
    axum::http::Request::builder()
        .method(method)
        .uri(path)
        .header(header::HOST, HOST)
}

async fn get(app: &Router, path: &str) -> Response {
    browser(app, "GET", path, "", "").await
}
async fn post(app: &Router, path: &str) -> Response {
    browser(app, "POST", path, "", "").await
}
async fn assert_status(app: &Router, status: &str) {
    assert_eq!(
        json_body(get(app, AUTH_STATUS).await).await,
        json!({"status":status})
    );
}

const SECURITY: &str = "CAgICAgICAgICAgICAgICA==";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\nfixture";
const QR_START: &str = "/api/miot/auth/qr/start";
const QR_IMAGE: &str = "/api/miot/auth/qr/image";
const QR_POLL: &str = "/api/miot/auth/qr/poll";
const AUTH_STATUS: &str = "/api/miot/auth/status";
const INVENTORY: &str = "/api/miot/inventory";
const INVENTORY_REFRESH: &str = "/api/miot/inventory/refresh";
const SELECTION: &str = "/api/miot/inventory/selection";
const HOMES: &str = "/app/v2/homeroom/gethome_merged";
const DEVICES: &str = "/app/v2/home/device_list_page";
const READ: &str = "/app/miotspec/prop/get";
const WRITE: &str = "/app/miotspec/prop/set";
const SPEC: &str = "urn:miot-spec-v2:device:outlet:0000A002:fixture:1";

#[derive(Default)]
struct Fixture {
    polls: AtomicUsize,
    renewals: AtomicUsize,
    writes: AtomicUsize,
}

async fn approve(State(fixture): State<Arc<Fixture>>, headers: axum::http::HeaderMap) -> Response {
    assert!(
        headers[header::COOKIE]
            .to_str()
            .unwrap()
            .starts_with("deviceId=")
    );
    if fixture.polls.fetch_add(1, Ordering::SeqCst) == 0 {
        return Json(json!({"code":70016})).into_response();
    }
    Json(json!({"code":0,"userId":42,"cUserId":"fixture-account","passToken":"fixture-pass","ssecurity":SECURITY,"location":"/sts"})).into_response()
}

async fn renew_session(
    State(fixture): State<Arc<Fixture>>,
    headers: axum::http::HeaderMap,
) -> Json<Value> {
    assert!(
        headers[header::COOKIE]
            .to_str()
            .unwrap()
            .contains("passToken=fixture-pass")
    );
    match fixture.renewals.fetch_add(1, Ordering::SeqCst) {
        0 => Json(json!({"code":0,"userId":"42","location":"/sts-renewed"})),
        _ => Json(json!({"code":70002})),
    }
}

async fn cloud(
    State(fixture): State<Arc<Fixture>>,
    uri: axum::http::Uri,
    headers: axum::http::HeaderMap,
    body: String,
) -> Response {
    let cookie = headers[header::COOKIE].to_str().unwrap();
    assert!(cookie.contains("userId=42"));
    assert!(cookie.contains("cUserId=fixture-account"));
    assert!(!headers.contains_key(header::AUTHORIZATION));
    assert!(!cookie.contains("fixture-pass"));
    assert_eq!(headers["MIOT-ENCRYPT-ALGORITHM"], "ENCRYPT-RC4");
    let form: HashMap<_, _> = url::form_urlencoded::parse(body.as_bytes()).collect();
    assert_eq!(form["ssecurity"], SECURITY);
    let mut key = Sha256::new();
    key.update(
        base64::engine::general_purpose::STANDARD
            .decode(SECURITY)
            .unwrap(),
    );
    key.update(
        base64::engine::general_purpose::STANDARD
            .decode(form["_nonce"].as_bytes())
            .unwrap(),
    );
    let key = key.finalize();
    let stream = || {
        let mut cipher = Rc4::new_from_slice(&key).unwrap();
        cipher.apply_keystream(&mut [0; 1024]);
        cipher
    };
    let mut input = base64::engine::general_purpose::STANDARD
        .decode(form["data"].as_bytes())
        .unwrap();
    stream().apply_keystream(&mut input);
    let input: Value = serde_json::from_slice(&input).unwrap();
    let result = match uri.path() {
        HOMES
            if !cookie.contains("serviceToken=fixture-renewed")
                && fixture.renewals.load(Ordering::SeqCst) < 2 =>
        {
            return Json(json!({"code":2})).into_response();
        }
        HOMES => {
            json!({"homelist":[{"id":1,"name":"Home","roomlist":[{"id":2,"name":"Room","dids":["fixture-outlet"]}]}]})
        }
        DEVICES => {
            json!({"list":[{"did":"fixture-outlet","name":"Outlet","spec_type":SPEC,"token":"discarded-local-key"}]})
        }
        READ => {
            assert_eq!(
                input["params"],
                json!([{"did":"fixture-outlet","siid":2,"piid":1}])
            );
            json!([{"did":"fixture-outlet","siid":2,"piid":1,"code":0,"value":true}])
        }
        WRITE => {
            assert_eq!(
                input["params"],
                json!([{"did":"fixture-outlet","siid":2,"piid":1,"value":false}])
            );
            let attempts = fixture.writes.fetch_add(1, Ordering::SeqCst);
            if attempts > 0 {
                return StatusCode::BAD_GATEWAY.into_response();
            }
            json!([{"did":"fixture-outlet","siid":2,"piid":1,"code":0}])
        }
        _ => panic!("unexpected cloud operation"),
    };
    let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    gzip.write_all(json!({"code":0,"result":result}).to_string().as_bytes())
        .unwrap();
    let mut encoded = gzip.finish().unwrap();
    stream().apply_keystream(&mut encoded);
    (
        [("MIOT-CONTENT-ENCODING", "gzip")],
        base64::engine::general_purpose::STANDARD.encode(encoded),
    )
        .into_response()
}

async fn browser(
    app: &Router,
    method: &str,
    path: &str,
    cookie: &str,
    body: &'static str,
) -> Response {
    app.clone()
        .oneshot(
            request(method, path)
                .header(header::ORIGIN, ORIGIN)
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap()
}

async fn json_body(response: Response) -> Value {
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), 16 * 1024).await.unwrap();
    serde_json::from_slice(&body).unwrap()
}

#[tokio::test]
async fn dashboard_timeout_reuses_the_in_flight_xiaomi_poll() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin: Url = format!("http://{}/", listener.local_addr().unwrap())
        .parse()
        .unwrap();
    let polls = Arc::new(AtomicUsize::new(0));
    let approval = Arc::new(tokio::sync::Notify::new());
    let upstream = Router::new()
        .route(
            "/longPolling/loginUrl",
            get_route(|| async { Json(json!({"code":0,"qr":"/image","lp":"/poll","timeout":30})) }),
        )
        .route("/image", get_route(|| async { PNG }))
        .route(
            "/poll",
            get_route({
                let polls = Arc::clone(&polls);
                let approval = Arc::clone(&approval);
                move || async move {
                    if polls.fetch_add(1, Ordering::SeqCst) == 0 {
                        return StatusCode::FORBIDDEN.into_response();
                    }
                    approval.notified().await;
                    Json(json!({"code":0,"userId":42,"ssecurity":SECURITY,"location":"/sts"}))
                        .into_response()
                }
            }),
        )
        .route(
            "/sts",
            get_route(|| async { [(header::SET_COOKIE, "serviceToken=fixture-initial")] }),
        );
    let server = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });
    let temp = tempfile::tempdir().unwrap();
    let management = assemble(
        inventory::Cloud::session_fixture(origin.clone()),
        mi_account::AccountApi::fixture(origin),
        Site::loopback(PORT),
        &temp.path().join("private"),
        Duration::from_secs(2),
    )
    .unwrap();
    let app = &management.router;
    let cookie = |response: &Response| {
        response.headers()[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_owned()
    };
    let rejected = browser(app, "POST", QR_START, "", r#"{"region":"cn"}"#).await;
    let denied = browser(app, "POST", QR_POLL, &cookie(&rejected), "").await;
    assert_eq!(denied.status(), StatusCode::UNAUTHORIZED);
    assert!(to_bytes(denied.into_body(), 1024).await.unwrap().is_empty());
    assert_status(app, "disconnected").await;
    let start = browser(app, "POST", QR_START, "", r#"{"region":"cn"}"#).await;
    let cookie = cookie(&start);
    let first = browser(app, "POST", QR_POLL, &cookie, "").await;
    assert_eq!(json_body(first).await, json!({"status":"authorizing"}));
    assert_eq!(polls.load(Ordering::SeqCst), 2);
    assert_eq!(post(app, QR_POLL).await.status(), StatusCode::GONE);
    approval.notify_one();
    let second = browser(app, "POST", QR_POLL, &cookie, "").await;
    assert_eq!(json_body(second).await, json!({"status":"authorized"}));
    assert_eq!(polls.load(Ordering::SeqCst), 2);
    assert_status(app, "authorized").await;
    server.abort();
}

#[tokio::test]
async fn standalone_qr_confirms_only_in_the_initiating_browser_and_bridges_after_renewal() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fixture = Arc::new(Fixture::default());
    let upstream = Router::new()
        .route(
            "/longPolling/loginUrl",
            get_route(|| async {
                Json(json!({"code":0,"qr":"/image","lp":"/poll","timeout":300}))
            }),
        )
        .route("/image", get_route(|| async { PNG }))
        .route("/poll", get_route(approve))
        .route(
            "/sts",
            get_route(|| async {
                (
                    StatusCode::FOUND,
                    [
                        (
                            header::SET_COOKIE,
                            "serviceToken=fixture-initial; Secure; HttpOnly",
                        ),
                        (header::LOCATION, "https://unexpected.invalid/never-visit"),
                    ],
                )
            }),
        )
        .route(
            "/sts-renewed",
            get_route(|| async {
                [(
                    header::SET_COOKIE,
                    "serviceToken=fixture-renewed; Secure; HttpOnly",
                )]
            }),
        )
        .route("/pass/serviceLogin", get_route(renew_session))
        .route("/spec", get_route(|| async {
            Json(json!({"type":SPEC,"services":[{"iid":2,"type":"urn:miot-spec-v2:service:outlet:0","properties":[
                {"iid":1,"type":"urn:miot-spec-v2:property:on:0","format":"bool","access":["read","write"]}
            ]}]}))
        }))
        .route(HOMES, axum::routing::post(cloud))
        .route(DEVICES, axum::routing::post(cloud))
        .route(READ, axum::routing::post(cloud))
        .route(WRITE, axum::routing::post(cloud))
        .with_state(fixture.clone());
    let origin: Url = format!("http://{}/", listener.local_addr().unwrap())
        .parse()
        .unwrap();
    let server = tokio::spawn(async move {
        axum::serve(listener, upstream).await.unwrap();
    });
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("private");
    let open = || {
        assemble(
            inventory::Cloud::session_fixture(origin.clone()),
            mi_account::AccountApi::fixture(origin.clone()),
            Site::loopback(PORT),
            &dir,
            Duration::from_secs(2),
        )
        .unwrap()
    };
    let management = open();
    let app = &management.router;
    let start = browser(app, "POST", QR_START, "", r#"{"region":"cn"}"#).await;
    let cookie_header = start.headers()[header::SET_COOKIE].to_str().unwrap();
    assert!(cookie_header.contains("HttpOnly; SameSite=Lax"));
    let cookie = cookie_header.split(';').next().unwrap().to_owned();
    assert_eq!(json_body(start).await, json!({"expires_in":300}));
    assert_status(app, "disconnected").await;
    assert_eq!(
        json_body(browser(app, "GET", AUTH_STATUS, &cookie, "").await).await,
        json!({"status":"authorizing"})
    );
    assert_eq!(get(app, QR_IMAGE).await.status(), StatusCode::NOT_FOUND);
    assert_eq!(post(app, QR_POLL).await.status(), StatusCode::GONE);
    let image = browser(app, "GET", QR_IMAGE, &cookie, "").await;
    assert_eq!(image.headers()[header::CACHE_CONTROL], "no-store");
    assert_eq!(image.headers()[header::CONTENT_TYPE], "image/png");
    assert_eq!(
        to_bytes(image.into_body(), 1024).await.unwrap().as_ref(),
        PNG
    );
    assert_eq!(
        json_body(browser(app, "POST", QR_POLL, &cookie, "").await).await,
        json!({"status":"authorizing"})
    );
    assert_eq!(
        json_body(browser(app, "POST", QR_POLL, &cookie, "").await).await,
        json!({"status":"authorized"})
    );
    assert_eq!(
        browser(app, "GET", QR_IMAGE, &cookie, "").await.status(),
        StatusCode::NOT_FOUND
    );
    let link = management.devices.link().await.unwrap();
    drop(management);

    let management = open();
    let app = &management.router;
    let bridge = &management.devices;
    assert_eq!(bridge.link().await.unwrap(), link);
    assert_eq!(
        post(app, INVENTORY_REFRESH).await.status(),
        StatusCode::NO_CONTENT
    );
    assert_eq!(fixture.renewals.load(Ordering::SeqCst), 1);
    let snapshot = json_body(get(app, INVENTORY).await).await;
    assert_eq!(
        snapshot["snapshot"]["devices"][0]["locations"],
        json!([{"home_id":"1","room_id":"2"}])
    );
    for secret in [
        "fixture-initial",
        "fixture-renewed",
        "fixture-pass",
        SECURITY,
        "discarded-local-key",
    ] {
        assert!(!snapshot.to_string().contains(secret));
    }
    assert_eq!(
        browser(
            app,
            "POST",
            SELECTION,
            "",
            r#"{"id":"fixture-outlet","selected":true}"#
        )
        .await
        .status(),
        StatusCode::NO_CONTENT
    );
    let device = bridge.chosen().await.unwrap().pop().unwrap().1;
    let key = miot::Property {
        did: "fixture-outlet".into(),
        siid: 2,
        piid: 1,
    };
    let scope = device.key.split_once('/').unwrap().0.to_owned();
    let rows = bridge.read(scope, vec![key.clone()]).await.ok().unwrap();
    assert_eq!(rows[0].0.value, Some(json!(true)));
    let acknowledged = bridge
        .write_properties(
            device.key.clone(),
            device.urn.clone(),
            vec![(key.clone(), json!(false))],
            None,
            0,
        )
        .await
        .ok();
    assert_eq!(acknowledged, Some(1));
    let rejected = bridge
        .write_properties(device.key, device.urn, vec![(key, json!(false))], None, 0)
        .await
        .ok();
    assert_eq!(rejected, Some(0));
    assert_eq!(fixture.writes.load(Ordering::SeqCst), 2);
    assert_eq!(
        post(app, "/api/miot/auth/refresh").await.status(),
        StatusCode::UNAUTHORIZED
    );
    let dormant = json!({"status":"disconnected","reauthorization_required":true});
    assert_eq!(json_body(get(app, AUTH_STATUS).await).await, dormant);
    assert_eq!(bridge.link().await, Some(link));
    assert!(bridge.chosen().await.is_none());
    drop(management);

    let management = open();
    let app = &management.router;
    assert_eq!(json_body(get(app, AUTH_STATUS).await).await, dormant);
    let start = browser(app, "POST", QR_START, "", r#"{"region":"de"}"#).await;
    let cookie = start.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    assert_eq!(
        browser(app, "POST", QR_POLL, cookie, "").await.status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(management.devices.link().await, Some(link));
    let start = browser(app, "POST", QR_START, "", r#"{"region":"cn"}"#).await;
    let cookie = start.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    assert_eq!(
        json_body(browser(app, "POST", QR_POLL, cookie, "").await).await,
        json!({"status":"authorized"})
    );
    assert_eq!(management.devices.link().await, Some(link));
    assert_eq!(
        post(app, INVENTORY_REFRESH).await.status(),
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        json_body(get(app, SELECTION).await).await["selected"],
        json!(["fixture-outlet"])
    );
    assert_eq!(
        post(app, "/api/miot/auth/unlink").await.status(),
        StatusCode::SEE_OTHER
    );
    assert!(management.devices.link().await.is_none());
    server.abort();
}

use axum::routing::get as get_route;
