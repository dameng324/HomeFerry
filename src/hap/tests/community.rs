use hap_tlv8::Tlv8Reader;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::*;

const TLV: &str = "application/pairing+tlv8";
const SETUP_M1: &[u8] = &[0, 1, 0, 6, 1, 1];

async fn pair(address: SocketAddr) -> (ControllerKeypair, StoredAccessory, SecureSession) {
    let admin = ControllerKeypair::generate(ADMIN_ID.into());
    let (pairing, session) = hap_pairing::pair(
        HapConnection::connect(address).await.unwrap(),
        SETUP_CODE,
        &admin,
    )
    .await
    .unwrap();
    (
        admin,
        StoredAccessory {
            pairing,
            transport: StoredTransport::Ip { addr: address },
        },
        session,
    )
}

async fn setup_m1(connection: &mut HapConnection) -> Vec<(u8, Vec<u8>)> {
    let response = connection
        .request("POST", "/pair-setup", TLV, SETUP_M1)
        .await
        .unwrap();
    assert_eq!(response.status, 200);
    let fields = Tlv8Reader::parse(&response.body).unwrap();
    assert!(fields.iter().any(|(tag, value)| *tag == 6 && value == &[2]));
    fields
}

// HAP-NodeJS HAPServer.spec.ts: the M1 reset prevention cases and paired setup rejection.
#[tokio::test]
async fn pair_setup_state_is_per_connection_and_existing_pairing_is_retained() {
    tokio::time::timeout(Duration::from_secs(8), async {
        let directory = tempfile::tempdir().unwrap();
        let (server, address) = launch(&directory.path().join("state"), "Pair Setup", false)
            .await
            .unwrap();
        let mut first = HapConnection::connect(address).await.unwrap();
        assert!(!setup_m1(&mut first).await.iter().any(|(tag, _)| *tag == 7));
        assert!(setup_m1(&mut first).await.iter().any(|(tag, _)| *tag == 7));
        drop(first);

        let mut abandoned = HapConnection::connect(address).await.unwrap();
        assert!(
            !setup_m1(&mut abandoned)
                .await
                .iter()
                .any(|(tag, _)| *tag == 7)
        );
        drop(abandoned);
        // Retry the handshake only while the listener is processing the socket close.
        let mut fresh = HapConnection::connect(address).await.unwrap();
        loop {
            let fields = setup_m1(&mut fresh).await;
            match fields.iter().find(|(tag, _)| *tag == 7) {
                None => break,
                Some((_, code)) => assert_eq!(code, &[7]), // Busy
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        // A second M1 terminates this attempt. Confirm a fresh, correctly paired controller works.
        assert!(setup_m1(&mut fresh).await.iter().any(|(tag, _)| *tag == 7));
        drop(fresh);
        let (_, _, mut session) = pair(address).await;
        let mut attempt = HapConnection::connect(address).await.unwrap();
        assert!(setup_m1(&mut attempt).await.contains(&(7, vec![6]))); // Unavailable
        assert_eq!(
            PairingsAdmin::new(&mut session).list().await.unwrap()[0].id,
            ADMIN_ID
        );
        server.shutdown().await.unwrap();
    })
    .await
    .unwrap();
}

// HAP-NodeJS HAPServer.spec.ts: GET /characteristics aid.iid format validation.
#[tokio::test]
async fn invalid_characteristic_id_returns_hap_invalid_value() {
    tokio::time::timeout(Duration::from_secs(8), async {
        let directory = tempfile::tempdir().unwrap();
        let (server, address) =
            launch(&directory.path().join("state"), "Characteristic IDs", false)
                .await
                .unwrap();
        let (_, _, session) = pair(address).await;
        for id in [
            "abc.5",
            "1.xyz",
            "1",
            "1.2.3",
            ".",
            ".5",
            "1.",
            "1.%205",
            "2.8,abc.def",
        ] {
            let response = session
                .request("GET", &format!("/characteristics?id={id}"), JSON, b"")
                .await
                .unwrap();
            assert_eq!(response.status, 400, "{id}");
            assert_eq!(
                serde_json::from_slice::<Value>(&response.body).expect("HAP error body"),
                json!({"status":-70410}),
                "{id}"
            );
        }
        assert_eq!(
            session
                .request("GET", "/characteristics?id=2.8", JSON, b"")
                .await
                .unwrap()
                .status,
            200
        );
        server.shutdown().await.unwrap();
    })
    .await
    .unwrap();
}

// HAP-NodeJS Accessory.spec.ts: update pairing and update permission with non-matching public key.
#[tokio::test]
async fn pairing_permission_changes_keep_the_existing_key() {
    tokio::time::timeout(Duration::from_secs(8), async {
        let directory = tempfile::tempdir().unwrap();
        let (server, address) = launch(
            &directory.path().join("state"),
            "Pairing permissions",
            false,
        )
        .await
        .unwrap();
        let (_, stored, mut admin) = pair(address).await;
        let peer = ControllerKeypair::generate(PEER_ID.into());
        let other_key = ControllerKeypair::generate(PEER_ID.into()).ltpk();
        PairingsAdmin::new(&mut admin)
            .add(PEER_ID, peer.ltpk(), false)
            .await
            .unwrap();
        let mut observer = hap_pairing::connect(&stored, &peer).await.unwrap();
        for (before, after) in [(false, false), (false, true), (true, true), (true, false)] {
            let list = PairingsAdmin::new(&mut admin).list().await.unwrap();
            assert_eq!(
                list.iter().find(|item| item.id == PEER_ID).unwrap().admin,
                before
            );
            assert!(
                PairingsAdmin::new(&mut admin)
                    .add(PEER_ID, other_key, !before)
                    .await
                    .is_err()
            );
            assert_eq!(PairingsAdmin::new(&mut admin).list().await.unwrap(), list);
            PairingsAdmin::new(&mut admin)
                .add(PEER_ID, peer.ltpk(), after)
                .await
                .unwrap();
            let updated = PairingsAdmin::new(&mut admin).list().await.unwrap();
            let saved = updated.iter().find(|item| item.id == PEER_ID).unwrap();
            assert_eq!((saved.admin, saved.ltpk), (after, peer.ltpk()));
            assert_eq!(
                PairingsAdmin::new(&mut observer).list().await.is_ok(),
                after
            );
        }
        assert_eq!(
            observer
                .request("GET", "/accessories", JSON, b"")
                .await
                .unwrap()
                .status,
            200
        );
        server.shutdown().await.unwrap();
    })
    .await
    .unwrap();
}

// HAP-NodeJS eventedhttp.spec.ts: ensure connection handling respects nature of unpair.
#[tokio::test]
async fn self_unpair_completes_reply_and_closes_every_session_for_that_controller() {
    tokio::time::timeout(Duration::from_secs(8), async {
        let directory = tempfile::tempdir().unwrap();
        let (server, address) = launch(&directory.path().join("state"), "Unpair", false)
            .await
            .unwrap();
        let (controller, stored, mut admin) = pair(address).await;
        let sibling = hap_pairing::connect(&stored, &controller).await.unwrap();
        let remaining = ControllerKeypair::generate(PEER_ID.into());
        PairingsAdmin::new(&mut admin)
            .add(PEER_ID, remaining.ltpk(), true)
            .await
            .unwrap();
        let mut survivor = hap_pairing::connect(&stored, &remaining).await.unwrap();
        let mut admin_events = admin.events();
        let mut sibling_events = sibling.events();
        PairingsAdmin::new(&mut admin)
            .remove(ADMIN_ID)
            .await
            .unwrap();
        assert!(admin_events.recv().await.is_none());
        assert!(sibling_events.recv().await.is_none());
        assert!(hap_pairing::connect(&stored, &controller).await.is_err());
        let list = PairingsAdmin::new(&mut survivor).list().await.unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, PEER_ID);
        server.shutdown().await.unwrap();
    })
    .await
    .unwrap();
}

// HAP-NodeJS Accessory.spec.ts: enabling and disabling event notifications.
#[tokio::test]
async fn unsubscribing_on_one_socket_preserves_other_subscriptions() {
    tokio::time::timeout(Duration::from_secs(8), async {
        let directory = tempfile::tempdir().unwrap();
        let (server, address) = launch(&directory.path().join("state"), "Subscriptions", true).await.unwrap();
        let (controller, stored, writer) = pair(address).await;
        let one = hap_pairing::connect(&stored, &controller).await.unwrap();
        let two = hap_pairing::connect(&stored, &controller).await.unwrap();
        let mut one_events = one.events();
        let mut two_events = two.events();
        for (session, aid, enabled) in [(&one, 2, true), (&one, 3, true), (&two, 2, true), (&one, 2, false)] {
            assert_eq!(request(session, "PUT", "/characteristics", json!({"characteristics":[{"aid":aid,"iid":8,"ev":enabled}]})).await.unwrap().status, 204);
        }
        let response = one.request("GET", "/characteristics?id=2.8,3.8&ev=1", JSON, b"").await.unwrap();
        let data: Value = serde_json::from_slice(&response.body).unwrap();
        assert_eq!(data["characteristics"][0]["ev"], false);
        assert_eq!(data["characteristics"][1]["ev"], true);
        assert_eq!(request(&writer, "PUT", "/characteristics", json!({"characteristics":[{"aid":2,"iid":8,"value":true},{"aid":3,"iid":8,"value":true}]})).await.unwrap().status, 204);
        for (events, aid) in [(&mut one_events, 3), (&mut two_events, 2)] {
            let event: Value = serde_json::from_slice(&events.recv().await.unwrap().body).unwrap();
            assert_eq!(event["characteristics"], json!([{"aid":aid,"iid":8,"value":true}]));
        }
        server.shutdown().await.unwrap();
        assert!(one_events.recv().await.is_none());
        assert!(two_events.recv().await.is_none());
    }).await.unwrap();
}

// HAP-python test_hap_protocol.py: test_explicit_close.
#[tokio::test]
async fn explicit_http_close_flushes_response_and_reaches_eof() {
    let directory = tempfile::tempdir().unwrap();
    let (server, address) = launch(&directory.path().join("state"), "Explicit close", false)
        .await
        .unwrap();
    let mut client = TcpStream::connect(address).await.unwrap();
    client
        .write_all(
            b"POST /identify HTTP/1.1\r\nHost: localhost\r\nConnection: keep-alive, Close\r\n\r\n",
        )
        .await
        .unwrap();
    let mut response = Vec::new();
    tokio::time::timeout(Duration::from_secs(2), client.read_to_end(&mut response))
        .await
        .expect("server did not close the connection")
        .unwrap();
    let message = std::str::from_utf8(&response).unwrap();
    let (headers, body) = message.split_once("\r\n\r\n").unwrap();
    assert!(headers.starts_with("HTTP/1.1 204 "));
    assert!(
        headers
            .lines()
            .any(|line| line.eq_ignore_ascii_case("Connection: close"))
    );
    assert!(body.is_empty());
    let mut fresh = HapConnection::connect(address).await.unwrap();
    for _ in 0..2 {
        assert_eq!(
            fresh
                .request("POST", "/identify", JSON, b"")
                .await
                .unwrap()
                .status,
            204
        );
    }
    server.shutdown().await.unwrap();
}
