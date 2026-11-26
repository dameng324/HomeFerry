use std::{error::Error, net::SocketAddr, path::Path};

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use hap_crypto::ControllerKeypair;
use hap_model::{CharacteristicType, ServiceType, parse_accessories};
use hap_pairing::{PairingsAdmin, StoredAccessory, StoredTransport};
use hap_transport::{HapConnection, SecureSession};
use serde_json::{Value, json};
use tower::ServiceExt;

use super::*;

mod community;
mod conformance;

const SETUP_CODE: &str = "246-81-357";
const ADMIN_ID: &str = "b7a4569e-4ac6-4537-97d1-39c2bcf6e79b";
const PEER_ID: &str = "7f899da8-3adb-4ec9-b57d-8e3d1c38d701";
const JSON: &str = "application/hap+json";

async fn launch(directory: &Path, name: &str, second: bool) -> io::Result<(Handle, SocketAddr)> {
    let (handle, addr) = start(
        Settings {
            port: 0,
            switch_name: name.into(),
            second_switch: second,
            ..Default::default()
        },
        Some(Zeroizing::new(SETUP_CODE.into())),
        directory,
        None,
    )
    .await?;
    Ok((handle, addr.into()))
}

async fn request(
    session: &SecureSession,
    method: &str,
    path: &str,
    body: Value,
) -> Result<hap_transport::HapResponse, Box<dyn Error>> {
    Ok(session
        .request(method, path, JSON, &serde_json::to_vec(&body)?)
        .await?)
}

#[tokio::test]
async fn idle_subscription_delivers_events_and_can_be_restored_on_reconnect() {
    const IDLE: Duration = Duration::from_secs(11 * 60);
    tokio::time::timeout(IDLE + Duration::from_secs(12), async {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().join("private");
        let (server, address) = launch(&directory, "Connection fixture", false)
            .await
            .unwrap();
        let controller = ControllerKeypair::generate(ADMIN_ID.into());
        let (pairing, session) = hap_pairing::pair(
            HapConnection::connect(address).await.unwrap(),
            SETUP_CODE,
            &controller,
        )
        .await
        .unwrap();
        let stored = StoredAccessory {
            pairing,
            transport: StoredTransport::Ip { addr: address },
        };
        let reader = server.status_reader();
        let revision = reader.status().unwrap().revision;
        let subscribe = json!({"characteristics":[{"aid":2,"iid":8,"ev":true}]});
        let write = |value| json!({"characteristics":[{"aid":2,"iid":8,"value":value}]});
        let mut events = session.events();
        assert_eq!(
            request(&session, "PUT", "/characteristics", subscribe.clone())
                .await
                .unwrap()
                .status,
            204
        );

        tokio::time::pause();
        tokio::time::advance(IDLE).await;
        tokio::time::resume();
        let writer = hap_pairing::connect(&stored, &controller).await.unwrap();
        assert_eq!(
            request(&writer, "PUT", "/characteristics", write(true))
                .await
                .unwrap()
                .status,
            204
        );
        let event = events.recv().await.expect("the idle subscription closed");
        assert_eq!(
            serde_json::from_slice::<Value>(&event.body).unwrap(),
            write(true)
        );
        drop(session);
        assert!(events.recv().await.is_none());

        let session = hap_pairing::connect(&stored, &controller).await.unwrap();
        let status = reader.status().unwrap();
        assert!(status.paired);
        assert_eq!(status.revision, revision);
        let response = session
            .request("GET", "/characteristics?id=2.8&ev=1", JSON, b"")
            .await
            .unwrap();
        assert_eq!(response.status, 200);
        assert_eq!(
            serde_json::from_slice::<Value>(&response.body).unwrap(),
            json!({"characteristics":[{"aid":2,"iid":8,"ev":false,"value":true}]})
        );
        let mut events = session.events();
        assert_eq!(
            request(&session, "PUT", "/characteristics", subscribe)
                .await
                .unwrap()
                .status,
            204
        );
        assert_eq!(
            request(&writer, "PUT", "/characteristics", write(false))
                .await
                .unwrap()
                .status,
            204
        );
        let event = events
            .recv()
            .await
            .expect("the replacement subscription closed");
        assert_eq!(
            serde_json::from_slice::<Value>(&event.body).unwrap(),
            write(false)
        );
        server.shutdown().await.unwrap();
    })
    .await
    .expect("connection lifecycle test timed out");
}

#[tokio::test]
async fn dashboard_qr_pairs_using_the_encoded_pin() {
    tokio::time::timeout(Duration::from_secs(12), async {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().join("private");
        let (server, address) = launch(&directory, "QR fixture", false).await.unwrap();
        let dashboard = |hap| {
            crate::dashboard::router(crate::dashboard::Settings {
                site: crate::management::Site::loopback(8080),
                requires_login: false,
                hap: Some(hap),
            })
        };
        let mut reader = server.status_reader();
        let post = |origin: &str| {
            Request::post("/api/management/hap/setup-qr")
                .header(header::HOST, "127.0.0.1:8080")
                .header(header::ORIGIN, origin)
                .body(Body::empty())
                .unwrap()
        };
        const LOCAL: &str = "http://127.0.0.1:8080";
        assert_eq!(
            dashboard(reader.clone())
                .oneshot(post(LOCAL))
                .await
                .unwrap()
                .status(),
            StatusCode::NOT_FOUND
        );
        // Simulate advertising here so the suite only depends on loopback.
        reader.advertise = true;
        let app = dashboard(reader.clone());
        assert_eq!(
            app.clone()
                .oneshot(post("http://outside.invalid"))
                .await
                .unwrap()
                .status(),
            StatusCode::FORBIDDEN
        );
        let response = app.clone().oneshot(post(LOCAL)).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
        assert_eq!(response.headers()[header::CONTENT_TYPE], "image/png");
        let image = to_bytes(response.into_body(), 16 * 1024).await.unwrap();
        let mut png = png::Decoder::new(std::io::Cursor::new(image))
            .read_info()
            .unwrap();
        let mut pixels = vec![0; png.output_buffer_size().unwrap()];
        let frame = png.next_frame(&mut pixels).unwrap();
        let mut scanner = quircs::Quirc::default();
        let decoded = scanner
            .identify(
                frame.width as usize,
                frame.height as usize,
                &pixels[..frame.buffer_size()],
            )
            .next()
            .unwrap()
            .unwrap()
            .decode()
            .unwrap();
        let uri = std::str::from_utf8(&decoded.payload)
            .unwrap()
            .strip_prefix("X-HM://")
            .unwrap();
        let (number, setup_id) = uri.split_at(9);
        let bits = u64::from_str_radix(number, 36).unwrap();
        assert_eq!(bits >> 31, 2);
        assert_eq!(bits >> 27 & 15, 2);
        let store = reader.bridge.upgrade().unwrap().store.clone();
        assert_eq!(setup_id, store.setup_id);
        let original_id = store.id.clone();
        let original_hash = hap_crypto::setup_hash(setup_id, &store.id);
        drop(store);
        let code = format!("{:08}", bits & 0x07ff_ffff);
        let pin = format!("{}-{}-{}", &code[..3], &code[3..5], &code[5..]);
        let controller = ControllerKeypair::generate(ADMIN_ID.into());
        let (pairing, session) = hap_pairing::pair(
            HapConnection::connect(address).await.unwrap(),
            &pin,
            &controller,
        )
        .await
        .unwrap();
        let initial = session
            .request("GET", "/accessories", JSON, b"")
            .await
            .unwrap();
        let graph = parse_accessories(&initial.body).unwrap();
        assert!(graph[0].services.iter().any(|service| {
            service.service_type == ServiceType::ProtocolInformation
                && service
                    .characteristics
                    .iter()
                    .any(|item| item.char_type == CharacteristicType::Version)
        }));
        let original_revision = reader.status().unwrap().revision;
        let operation = |path: &str, body: &'static str| {
            Request::post(path)
                .header(header::HOST, "127.0.0.1:8080")
                .header(header::ORIGIN, LOCAL)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body))
                .unwrap()
        };
        let refresh = app
            .clone()
            .oneshot(operation("/api/management/hap/refresh", ""))
            .await
            .unwrap();
        assert_eq!(refresh.status(), StatusCode::OK);
        let next_revision = original_revision + 1;
        assert_eq!(reader.status().unwrap().revision, next_revision);
        while session
            .request("GET", "/accessories", JSON, b"")
            .await
            .is_ok()
        {
            tokio::time::sleep(Duration::from_millis(70)).await;
        }
        let stored = StoredAccessory {
            pairing,
            transport: StoredTransport::Ip { addr: address },
        };
        let session = hap_pairing::connect(&stored, &controller).await.unwrap();
        assert_eq!(
            session
                .request("GET", "/accessories", JSON, b"")
                .await
                .unwrap()
                .status,
            200
        );
        assert_eq!(
            reader.status().unwrap().last_read_revision,
            Some(next_revision)
        );
        assert_eq!(
            app.clone().oneshot(post(LOCAL)).await.unwrap().status(),
            StatusCode::NOT_FOUND
        );
        let reset_path = "/api/management/hap/reset-pairings";
        assert_eq!(
            app.clone()
                .oneshot(operation(reset_path, r#"{"confirm":false}"#))
                .await
                .unwrap()
                .status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            app.clone()
                .oneshot(operation(reset_path, r#"{"confirm":true}"#))
                .await
                .unwrap()
                .status(),
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            app.oneshot(post(LOCAL)).await.unwrap().status(),
            StatusCode::OK
        );
        assert!(hap_pairing::connect(&stored, &controller).await.is_err());
        let (_, repaired) = hap_pairing::pair(
            HapConnection::connect(address).await.unwrap(),
            &pin,
            &controller,
        )
        .await
        .unwrap();
        drop(repaired);
        drop(session);
        server.shutdown().await.unwrap();
        let (restarted, _) = launch(&directory, "QR fixture", false).await.unwrap();
        let instance = restarted.status_reader().bridge.upgrade().unwrap();
        assert!(instance.store.paired());
        assert_eq!(instance.store.id, original_id);
        assert_eq!(
            hap_crypto::setup_hash(&instance.store.setup_id, &original_id),
            original_hash
        );
        drop(instance);
        restarted.shutdown().await.unwrap();
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn synthetic_switch_round_trip_with_independent_controller() -> Result<(), Box<dyn Error>> {
    tokio::time::timeout(Duration::from_secs(20), round_trip()).await?
}

async fn round_trip() -> Result<(), Box<dyn Error>> {
    let temp = tempfile::tempdir()?;
    let directory = temp.path().join("private");
    let (server, address) = launch(&directory, "Switch before rename", false).await?;
    let mut clear = HapConnection::connect(address).await?;
    assert_eq!(
        clear
            .request("GET", "/accessories", JSON, b"")
            .await?
            .status,
        470
    );
    drop(clear);

    let controller = ControllerKeypair::generate(ADMIN_ID.into());
    assert!(
        hap_pairing::pair(
            HapConnection::connect(address).await?,
            "246-81-356",
            &controller
        )
        .await
        .is_err()
    );
    let (pairing, mut session) = hap_pairing::pair(
        HapConnection::connect(address).await?,
        SETUP_CODE,
        &controller,
    )
    .await?;
    let stored = StoredAccessory {
        pairing,
        transport: StoredTransport::Ip { addr: address },
    };
    let initial = session.request("GET", "/accessories", JSON, b"").await?;
    assert_eq!(initial.status, 200);
    let accessories = parse_accessories(&initial.body)?;
    assert_eq!(accessories.len(), 2);
    let switch = accessories[1]
        .services
        .iter()
        .find(|service| service.service_type == ServiceType::Switch)
        .unwrap();
    let on = switch
        .characteristics
        .iter()
        .find(|c| c.char_type == CharacteristicType::On)
        .unwrap();
    assert_eq!((accessories[1].aid, switch.iid, on.iid), (2, 7, 8));

    let peer = ControllerKeypair::generate(PEER_ID.into());
    PairingsAdmin::new(&mut session)
        .add(PEER_ID, peer.ltpk(), false)
        .await?;
    assert_eq!(PairingsAdmin::new(&mut session).list().await?.len(), 2);
    let mut observer = hap_pairing::connect(&stored, &peer).await?;
    assert!(PairingsAdmin::new(&mut observer).list().await.is_err());
    let mut events = observer.events();
    assert_eq!(
        request(
            &observer,
            "PUT",
            "/characteristics",
            json!({"characteristics":[{"aid":2,"iid":8,"ev":true}]})
        )
        .await?
        .status,
        204
    );
    assert_eq!(
        request(
            &session,
            "PUT",
            "/characteristics",
            json!({"characteristics":[{"aid":2,"iid":8,"value":true}]})
        )
        .await?
        .status,
        204
    );
    let body: Value = serde_json::from_slice(&events.recv().await.ok_or("no event")?.body)?;
    assert_eq!(
        body["characteristics"][0],
        json!({"aid":2,"iid":8,"value":true})
    );
    let status = session
        .request("GET", "/characteristics?id=2.8", JSON, b"")
        .await?;
    assert_eq!(
        serde_json::from_slice::<Value>(&status.body)?["characteristics"][0]["value"],
        true
    );
    assert_eq!(
        request(
            &session,
            "PUT",
            "/characteristics",
            json!({"characteristics":[{"aid":2,"iid":8,"value":true}]})
        )
        .await?
        .status,
        204
    );
    assert!(
        tokio::time::timeout(Duration::from_millis(100), events.recv())
            .await
            .is_err()
    );
    drop(observer);
    drop(session);
    server.shutdown().await?;

    let restored = temp.path().join("restored");
    let backup = temp.path().join("backup");
    drop(crate::private::database(&directory, "xiaomi-session.redb")?);
    crate::backup::command(
        &directory,
        &["backup".into(), backup.clone().into_os_string()],
    )?;
    crate::backup::command(
        &restored,
        &[
            "restore".into(),
            backup.into_os_string(),
            "--confirm".into(),
        ],
    )?;
    let directory = restored;
    let (server, address) = start(
        Settings {
            port: 0,
            switch_name: "Renamed switch".into(),
            second_switch: true,
            ..Default::default()
        },
        None,
        &directory,
        None,
    )
    .await?;
    let stored = StoredAccessory {
        transport: StoredTransport::Ip {
            addr: address.into(),
        },
        ..stored
    };
    let mut session = hap_pairing::connect(&stored, &controller).await?;
    let rebuilt = session.request("GET", "/accessories", JSON, b"").await?;
    let after = parse_accessories(&rebuilt.body)?;
    assert_eq!(
        after.iter().map(|item| item.aid).collect::<Vec<_>>(),
        [1, 2, 3]
    );
    let switch = after[1]
        .services
        .iter()
        .find(|service| service.service_type == ServiceType::Switch)
        .unwrap();
    assert_eq!((switch.iid, switch.characteristics[0].iid), (7, 8));
    assert_eq!(PairingsAdmin::new(&mut session).list().await?.len(), 2);
    let observer = hap_pairing::connect(&stored, &peer).await?;
    PairingsAdmin::new(&mut session).remove(ADMIN_ID).await?;
    assert!(
        observer
            .request("GET", "/accessories", JSON, b"")
            .await
            .is_err()
    );
    drop(observer);
    drop(session);
    server.shutdown().await?;

    let (server, address) = launch(&directory, "Renamed switch", false).await?;
    let stored = StoredAccessory {
        transport: StoredTransport::Ip { addr: address },
        ..stored
    };
    assert!(hap_pairing::connect(&stored, &peer).await.is_err());
    let (new_pairing, _) = hap_pairing::pair(
        HapConnection::connect(address).await?,
        SETUP_CODE,
        &controller,
    )
    .await?;
    assert_eq!(new_pairing.pairing_id, stored.pairing.pairing_id);
    assert_eq!(new_pairing.ltpk, stored.pairing.ltpk);
    server.shutdown().await?;
    Ok(())
}

#[test]
fn topology_revision_is_durable_and_addresses_do_not_define_identity() -> io::Result<()> {
    let tmp = tempfile::tempdir()?;
    let directory = tmp.path().join("private");
    let topology = Topology {
        switch_name: "Original".into(),
        second_switch: false,
        live: false,
        schema: 1,
        firmware: "0.1.0".into(),
    };
    let store = Store::open(&directory, topology.clone())?;
    let id = store.id.clone();
    let key = store.signing.verifying_key();
    let code = store.generated_setup_code()?;
    assert!(canonical_code(code.clone()).is_some());
    assert_eq!(store.revision(), 1);
    drop(store);
    let changed = Topology {
        switch_name: "New name".into(),
        second_switch: true,
        ..topology
    };
    let store = Store::open(&directory, changed.clone())?;
    assert_eq!(store.revision(), 2);
    assert!(store.generated_setup_code()?.as_str() == code.as_str());
    assert_eq!(store.id, id);
    assert_eq!(store.signing.verifying_key(), key);
    drop(store);
    assert_eq!(Store::open(&directory, changed.clone())?.revision(), 2);
    let migration = Topology {
        schema: 2,
        firmware: "0.2.0".into(),
        ..changed.clone()
    };
    let migrated = Store::open(&directory, migration)?;
    assert_eq!(migrated.revision(), 3);
    assert_eq!(migrated.id, id);
    assert_eq!(migrated.signing.verifying_key(), key);
    drop(migrated);
    assert!(Store::open(&directory, changed.clone()).is_err());
    std::fs::write(directory.join("hap.redb"), b"corrupted fixture database")?;
    assert!(Store::open(&directory, changed).is_err());
    Ok(())
}
