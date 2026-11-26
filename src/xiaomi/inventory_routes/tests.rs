use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering::SeqCst};

use base64::{Engine, engine::general_purpose::STANDARD};
use rc4::{KeyInit, Rc4, StreamCipher};
use sha2::{Digest, Sha256};
use url::Url;

use super::*;
use crate::{
    mi_account,
    xiaomi::{Credentials, Management, assemble, save},
};

use axum::{
    body::{Body, to_bytes},
    extract::Query,
    http::{Request, header},
};
use tokio::{net::TcpListener, sync::Notify};
use tower::ServiceExt;

mod mvp;

const HOST: &str = "127.0.0.1:8080";
const ORIGIN: &str = "http://127.0.0.1:8080";
const AUTH: &str = "/api/miot/auth";
const MOVED: u8 = 1;
const PARTIAL: u8 = 2;
const REPEATING: u8 = 3;
const EXPIRED_REMOTE: u8 = 4;
const FORBIDDEN: u8 = 5;
const REVOKED: u8 = 6;
const RATE_LIMITED: u8 = 7;
const TOO_MANY_PAGES: u8 = 9;
const TOO_LARGE: u8 = 10;

#[derive(Default)]
struct Mock {
    mode: AtomicU8,
    requests: AtomicUsize,
    refreshes: AtomicUsize,
    wait_once: AtomicBool,
    entered: Notify,
    release: Notify,
}

async fn renew(State(mock): State<Arc<Mock>>) -> Response {
    mock.refreshes.fetch_add(1, SeqCst);
    if mock.mode.load(SeqCst) == REVOKED {
        return Json(json!({"code":70002})).into_response();
    }
    Json(json!({"code":0,"userId":"42","location":"/sts"})).into_response()
}

async fn fixture_payload(request: Request<Body>) -> Value {
    assert!(!request.headers().contains_key(header::AUTHORIZATION));
    assert_eq!(request.headers()["MIOT-ENCRYPT-ALGORITHM"], "ENCRYPT-RC4");
    let body = to_bytes(request.into_body(), 16000).await.unwrap();
    let form: BTreeMap<_, _> = url::form_urlencoded::parse(&body).collect();
    let mut hash = Sha256::new();
    hash.update(STANDARD.decode("CAgICAgICAgICAgICAgICA==").unwrap());
    hash.update(STANDARD.decode(form["_nonce"].as_bytes()).unwrap());
    let mut cipher = Rc4::new_from_slice(&hash.finalize()).unwrap();
    cipher.apply_keystream(&mut [0; 1024]);
    let mut payload = STANDARD.decode(form["data"].as_bytes()).unwrap();
    cipher.apply_keystream(&mut payload);
    serde_json::from_slice(&payload).unwrap()
}

fn fixture_management(root: &str, directory: &std::path::Path, timeout: Duration) -> Management {
    let origin: Url = format!("{root}/").parse().unwrap();
    assemble(
        inventory::Cloud::session_fixture(origin.clone()),
        mi_account::AccountApi::fixture(origin),
        crate::management::Site::loopback(8080),
        directory,
        timeout,
    )
    .unwrap()
}

async fn seed(manage: &Management) {
    save(
        &manage.devices.0,
        Some(Credentials {
            link: [1; 16],
            session: mi_account::Session::fixture(),
        }),
    )
    .await
    .unwrap();
}

async fn cloud(State(mock): State<Arc<Mock>>, request: Request<Body>) -> Response {
    mock.requests.fetch_add(1, SeqCst);
    let mode = mock.mode.load(SeqCst);
    let cookie = request.headers()[header::COOKIE].to_str().unwrap();
    let initial = cookie.contains("serviceToken=fixture-initial");
    let path = request.uri().path().to_owned();
    if mock.wait_once.swap(false, SeqCst) {
        mock.entered.notify_one();
        mock.release.notified().await;
    }
    if mode == FORBIDDEN {
        return StatusCode::FORBIDDEN.into_response();
    }
    if mode == RATE_LIMITED {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    if mode == TOO_LARGE {
        return vec![b'x'; 1024 * 1024 + 1].into_response();
    }
    if path.ends_with("device_list_page")
        && ((mode == EXPIRED_REMOTE && initial) || mode == REVOKED)
    {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let body = fixture_payload(request).await;
    match path.as_str() {
        "/app/v2/homeroom/gethome_merged" => {
            assert_eq!(body["fetch_share"], true);
            envelope(
                json!({"homelist":[{"id":11,"uid":"42","name":"Home <11>","dids":["lamp","loose"],"roomlist":[{"id":1,"name":"Kitchen","dids":if mode == MOVED { json!([]) } else { json!(["lamp"]) }}]}], "share_home_list":[{"id":"22","name":"Other home","roomlist":[{"id":31,"name":"Hall","dids":["lamp"]}]}], "has_more":true,"max_id":"membership-cursor"}),
            )
        }
        "/app/v2/homeroom/get_dev_room_page" => {
            assert_eq!(body["start_id"], "membership-cursor");
            envelope(
                json!({"info":[{"id":"11","roomlist":[{"id":"2","name":"Office","dids":if mode == MOVED { json!(["toaster","lamp"]) } else { json!(["toaster"]) }}]}],"has_more":false}),
            )
        }
        "/app/v2/home/device_list_page" if body["dids"] == json!(["toaster"]) => envelope(
            json!({"list": if mode == PARTIAL { json!([]) } else { json!([{"did":"toaster","name":"Kitchen timer","model":"example.timer"}]) }}),
        ),
        "/app/v2/home/device_list_page" if mode == TOO_MANY_PAGES => {
            let page = body["start_did"]
                .as_str()
                .map_or(0, |cursor| cursor.parse::<u32>().unwrap());
            envelope(json!({"list":[], "has_more":true,"next_start_did":(page + 1).to_string()}))
        }
        "/app/v2/home/device_list_page" => {
            assert_eq!(body["dids"], json!([]));
            if body.get("start_did").is_none() {
                let name = if mode == MOVED {
                    "Renamed <lamp>"
                } else {
                    "<script>fixture</script>"
                };
                envelope(
                    json!({"list":[{"did":"lamp","name":name,"model":"example.light","spec_type":"urn:miot-spec-v2:device:light:0:fixture:1","isOnline":true,"token":"never-return-these-fixture-credentials","local_ip":"192.0.2.17"}],"has_more":true,"next_start_did":"catalog-cursor"}),
                )
            } else {
                assert_eq!(body["start_did"], "catalog-cursor");
                envelope(
                    json!({"list":[{"did":"lamp","name":"duplicate"},{"did":"loose","name":"Unplaced"},{"did":"shared","name":"Direct share","owner":{"userid":99,"nickname":"not-exported"},"isOnline":false}],"has_more":mode == REPEATING,"next_start_did":"catalog-cursor"}),
                )
            }
        }
        _ => panic!("unexpected inventory route"),
    }
}

fn envelope(result: Value) -> Response {
    Json(json!({"code":0,"result":result})).into_response()
}

struct Fixture {
    manage: Management,
    mock: Arc<Mock>,
    worker: tokio::task::JoinHandle<()>,
    _directory: tempfile::TempDir,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        self.worker.abort();
    }
}

async fn fixture(mode: u8) -> Fixture {
    fixture_with_timeout(mode, Duration::from_secs(10)).await
}

async fn fixture_with_timeout(mode: u8, timeout: Duration) -> Fixture {
    let mock = Arc::new(Mock::default());
    mock.mode.store(mode, SeqCst);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let root = format!("http://{}", listener.local_addr().unwrap());
    let app = Router::new()
        .route("/pass/serviceLogin", get(renew))
        .route(
            "/sts",
            get(|| async { [(header::SET_COOKIE, "serviceToken=fixture-renewed")] }),
        )
        .fallback(post(cloud))
        .with_state(mock.clone());
    let worker = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    let directory = tempfile::tempdir().unwrap();
    let manage = fixture_management(&root, &directory.path().join("state"), timeout);
    Fixture {
        _directory: directory,
        manage,
        mock,
        worker,
    }
}

async fn call(app: &Router, method: &str, url: &str) -> Response {
    app.clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(url)
                .header(header::HOST, HOST)
                .header(header::ORIGIN, ORIGIN)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}

async fn snapshot(app: &Router) -> Value {
    let response = call(app, "GET", BASE).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    serde_json::from_slice(&to_bytes(response.into_body(), 64 * 1024).await.unwrap()).unwrap()
}

fn device<'a>(snapshot: &'a Value, id: &str) -> &'a Value {
    snapshot["snapshot"]["devices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == id)
        .unwrap()
}

#[tokio::test]
async fn inventory_merges_paginated_locations_and_preserves_last_complete_snapshot() {
    tokio::time::timeout(Duration::from_secs(12), async {
        let Fixture {
            ref manage,
            ref mock,
            ..
        } = fixture(0).await;
        let app = &manage.router;
        assert_eq!(snapshot(app).await["status"], "disconnected");
        seed(manage).await;
        assert_eq!(snapshot(app).await["status"], "empty");
        mock.wait_once.store(true, SeqCst);
        let refresh_app = app.clone();
        let request = tokio::spawn(async move { call(&refresh_app, "POST", REFRESH).await });
        mock.entered.notified().await;
        assert_eq!(snapshot(app).await["refreshing"], true);
        assert_eq!(
            call(app, "POST", &format!("{AUTH}/unlink")).await.status(),
            StatusCode::CONFLICT
        );
        mock.release.notify_one();
        assert_eq!(request.await.unwrap().status(), StatusCode::NO_CONTENT);
        let first = snapshot(app).await;
        assert_eq!(first["status"], "ready");
        assert_eq!(first["snapshot"]["homes"][1]["shared"], true);
        assert_eq!(first["snapshot"]["devices"].as_array().unwrap().len(), 4);
        assert_eq!(
            device(&first, "lamp")["locations"],
            json!([{"home_id":"11","room_id":"1"},{"home_id":"22","room_id":"31"}])
        );
        assert_eq!(device(&first, "lamp")["name"], "<script>fixture</script>");
        assert_eq!(
            device(&first, "loose")["locations"],
            json!([{"home_id":"11","room_id":null}])
        );
        assert_eq!(device(&first, "shared")["directly_shared"], true);
        assert_eq!(device(&first, "shared")["locations"], json!([]));
        assert_eq!(
            device(&first, "toaster")["locations"],
            json!([{"home_id":"11","room_id":"2"}])
        );
        assert_eq!(device(&first, "toaster")["online"], Value::Null);
        assert!(!first.to_string().contains("never-return"));
        assert!(!first.to_string().contains("192.0.2.17"));
        let page = call(app, "GET", VIEW).await;
        assert_eq!(page.headers()[header::REFERRER_POLICY], "same-origin");
        let html = to_bytes(page.into_body(), 64 * 1024).await.unwrap();
        let html = std::str::from_utf8(&html).unwrap();
        assert!(html.contains("&lt;script&gt;fixture&lt;/script&gt;"));
        assert!(!html.contains("<script>"));

        mock.mode.store(MOVED, SeqCst);
        assert_eq!(
            call(app, "POST", VIEW).await.status(),
            StatusCode::SEE_OTHER
        );
        let moved = snapshot(app).await;
        assert_eq!(device(&moved, "lamp")["id"], device(&first, "lamp")["id"]);
        assert_eq!(device(&moved, "lamp")["name"], "Renamed <lamp>");
        assert_eq!(
            device(&moved, "lamp")["locations"][0],
            json!({"home_id":"11","room_id":"2"})
        );
        for (mode, expected_requests, error) in [
            (PARTIAL, 5, "incomplete_inventory"),
            (REPEATING, 4, "incomplete_inventory"),
            (TOO_MANY_PAGES, 32, "inventory_limit"),
            (TOO_LARGE, 1, "inventory_limit"),
        ] {
            let before = mock.requests.load(SeqCst);
            mock.mode.store(mode, SeqCst);
            assert_eq!(
                call(app, "POST", REFRESH).await.status(),
                StatusCode::BAD_GATEWAY
            );
            assert_eq!(mock.requests.load(SeqCst) - before, expected_requests);
            let stale = snapshot(app).await;
            assert_eq!(stale["status"], "stale");
            assert_eq!(stale["last_error"], error);
            assert_eq!(stale["snapshot"], moved["snapshot"]);
        }
        assert_eq!(
            call(app, "POST", &format!("{AUTH}/unlink")).await.status(),
            StatusCode::SEE_OTHER
        );
        let removed = snapshot(app).await;
        assert_eq!(removed["status"], "disconnected");
        assert!(removed["snapshot"].is_null());
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn inventory_coordinates_refresh_without_retrying_forbidden_or_rate_limited_requests() {
    tokio::time::timeout(Duration::from_secs(10), async {
        let Fixture {
            ref manage,
            ref mock,
            ..
        } = fixture(EXPIRED_REMOTE).await;
        let app = &manage.router;
        seed(manage).await;
        assert_eq!(
            call(app, "POST", REFRESH).await.status(),
            StatusCode::NO_CONTENT
        );
        assert_eq!(mock.refreshes.load(SeqCst), 1);
        assert_eq!(mock.requests.load(SeqCst), 8); // Original partial pass, then a full restart.
        let before = snapshot(app).await;
        for (mode, code) in [
            (FORBIDDEN, StatusCode::FORBIDDEN),
            (RATE_LIMITED, StatusCode::TOO_MANY_REQUESTS),
        ] {
            mock.mode.store(mode, SeqCst);
            assert_eq!(call(app, "POST", REFRESH).await.status(), code);
            assert_eq!(mock.refreshes.load(SeqCst), 1);
            assert_eq!(snapshot(app).await["snapshot"], before["snapshot"]);
        }
        mock.mode.store(REVOKED, SeqCst);
        assert_eq!(
            call(app, "POST", REFRESH).await.status(),
            StatusCode::UNAUTHORIZED
        );
        let after = snapshot(app).await;
        assert_eq!(after["status"], "disconnected");
        assert_eq!(after["last_error"], "reauthorization_required");
        assert!(after["snapshot"].is_null());
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn inventory_rejects_cross_origin_refreshes() {
    tokio::time::timeout(Duration::from_secs(10), async {
        let Fixture {
            ref manage,
            ref mock,
            ..
        } = fixture(0).await;
        let app = &manage.router;
        seed(manage).await;
        for (host, origin) in [
            ("example.invalid:8080", ORIGIN),
            (HOST, "https://example.invalid"),
        ] {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri(REFRESH)
                        .header(header::HOST, host)
                        .header(header::ORIGIN, origin)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::FORBIDDEN);
        }
        assert_eq!(mock.requests.load(SeqCst), 0);
        assert_eq!(
            call(app, "POST", REFRESH).await.status(),
            StatusCode::NO_CONTENT
        );
        assert_eq!(mock.refreshes.load(SeqCst), 0);
        assert_eq!(snapshot(app).await["status"], "ready");
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn inventory_keeps_the_last_snapshot_after_a_provider_timeout() {
    let demo = fixture_with_timeout(0, Duration::from_millis(500)).await;
    seed(&demo.manage).await;
    let app = &demo.manage.router;
    assert_eq!(
        call(app, "POST", REFRESH).await.status(),
        StatusCode::NO_CONTENT
    );
    let existing = snapshot(app).await;
    demo.mock.wait_once.store(true, SeqCst);
    assert_eq!(
        call(app, "POST", REFRESH).await.status(),
        StatusCode::BAD_GATEWAY
    );
    let after = snapshot(app).await;
    assert_eq!(after["status"], "stale");
    assert_eq!(after["last_error"], "provider_unavailable");
    assert_eq!(after["snapshot"], existing["snapshot"]);
}
