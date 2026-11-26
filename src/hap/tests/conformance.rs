use super::*;
use crate::miot::Mapped;
use hap_tlv8::Tlv8Reader;

#[tokio::test]
async fn setup_challenge_and_unverified_http_routes() {
    let temp = tempfile::tempdir().unwrap();
    let (server, address) = launch(&temp.path().join("state"), "Setup fixture", false)
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        let mut connection = HapConnection::connect(address).await.unwrap();
        for (method, path) in [
            ("GET", "/accessories"),
            ("GET", "/characteristics?id=2.8"),
            ("PUT", "/characteristics"),
            ("PUT", "/prepare"),
            ("POST", "/pairings"),
        ] {
            let result = connection.request(method, path, JSON, b"").await.unwrap();
            assert_eq!(result.status, 470, "{method} {path}");
            if path == "/pairings" {
                assert!(result.body.is_empty());
            } else {
                assert_eq!(
                    serde_json::from_slice::<Value>(&result.body).unwrap(),
                    json!({"status": -70411})
                );
            }
        }
        assert_eq!(
            connection
                .request("POST", "/identify", JSON, b"")
                .await
                .unwrap()
                .status,
            204
        );
        let result = connection
            .request(
                "POST",
                "/pair-setup",
                "application/pairing+tlv8",
                &[0, 1, 0, 6, 1, 1],
            )
            .await
            .unwrap();
        assert_eq!(result.status, 200);
        let fields = Tlv8Reader::parse(&result.body).unwrap();
        let get = |tag| {
            fields
                .iter()
                .find(|(ty, _)| *ty == tag)
                .unwrap()
                .1
                .as_slice()
        };
        assert_eq!(get(6), [2]);
        assert_eq!(get(2).len(), 16);
        assert_eq!(get(3).len(), 384);
        drop(connection);
        let controller = ControllerKeypair::generate(ADMIN_ID.into());
        let (_, session) = hap_pairing::pair(
            HapConnection::connect(address).await.unwrap(),
            SETUP_CODE,
            &controller,
        )
        .await
        .unwrap();
        let mut unverified = HapConnection::connect(address).await.unwrap();
        for result in [
            unverified
                .request("POST", "/identify", JSON, b"")
                .await
                .unwrap(),
            session
                .request("POST", "/identify", JSON, b"")
                .await
                .unwrap(),
        ] {
            assert_eq!(result.status, 400);
            assert_eq!(
                serde_json::from_slice::<Value>(&result.body).unwrap(),
                json!({"status": -70401})
            );
        }
        server.shutdown().await.unwrap();
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn execute_write_without_preparation_has_no_side_effect() {
    let graph = model::Graph::new(topology(), None);
    let mut subscriptions = model::Subscriptions::new();
    let response = graph
        .put(
            br#"{"pid":42,"characteristics":[{"aid":2,"iid":8,"value":true,"ev":true}]}"#,
            &mut subscriptions,
            &mut TimedWrite::default(),
            17,
        )
        .await;
    assert_eq!(response.status, 207);
    assert_eq!(
        serde_json::from_slice::<Value>(&response.body).unwrap(),
        json!({"characteristics":[{"aid":2,"iid":8,"status":-70410}]})
    );
    assert!(subscriptions.is_empty());
    let response = graph.get("/characteristics?id=2.8", &subscriptions, "fixture");
    assert_eq!(
        serde_json::from_slice::<Value>(&response.body).unwrap()["characteristics"][0]["value"],
        false
    );
}

#[tokio::test]
async fn prepare_write_can_only_execute_once_on_the_prepared_session() {
    let temp = tempfile::tempdir().unwrap();
    let (server, address) = launch(&temp.path().join("state"), "Timed write fixture", false)
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(12), async {
        let controller = ControllerKeypair::generate(ADMIN_ID.into());
        let (pairing, session) = hap_pairing::pair(
            HapConnection::connect(address).await.unwrap(),
            SETUP_CODE,
            &controller,
        )
        .await
        .unwrap();
        let saved = StoredAccessory {
            pairing,
            transport: StoredTransport::Ip { addr: address },
        };
        let second = hap_pairing::connect(&saved, &controller).await.unwrap();
        let prepare = |pid, ttl| json!({"pid":pid, "ttl":ttl});
        let execute =
            |pid, value| json!({"pid":pid, "characteristics":[{"aid":2,"iid":8,"value":value}]});
        for ttl in [json!(0), json!(-1), json!(4_294_967_296_u64), json!("1000")] {
            assert_eq!(
                request(&session, "PUT", "/prepare", prepare(1337, ttl))
                    .await
                    .unwrap()
                    .status,
                400
            );
        }
        let prepared = request(&session, "PUT", "/prepare", prepare(1337, json!(1000)))
            .await
            .unwrap();
        assert_eq!(prepared.status, 200);
        assert_eq!(
            serde_json::from_slice::<Value>(&prepared.body).unwrap(),
            json!({"status":0})
        );
        let wrong_connection = request(&second, "PUT", "/characteristics", execute(1337, true))
            .await
            .unwrap();
        assert_eq!(wrong_connection.status, 207);
        assert_eq!(
            serde_json::from_slice::<Value>(&wrong_connection.body).unwrap()["characteristics"][0]
                ["status"],
            -70410
        );
        assert_eq!(
            request(&session, "PUT", "/characteristics", execute(1337, true))
                .await
                .unwrap()
                .status,
            204
        );
        assert_eq!(
            request(&session, "PUT", "/characteristics", execute(1337, false))
                .await
                .unwrap()
                .status,
            207
        );
        let read = session
            .request("GET", "/characteristics?id=2.8", JSON, b"")
            .await
            .unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&read.body).unwrap()["characteristics"][0]["value"],
            true
        );

        assert_eq!(
            request(&session, "PUT", "/prepare", prepare(1337, json!(1000)))
                .await
                .unwrap()
                .status,
            200
        );
        assert_eq!(
            request(&session, "PUT", "/prepare", prepare(13337, json!(100)))
                .await
                .unwrap()
                .status,
            200
        );
        assert_eq!(
            request(&session, "PUT", "/characteristics", execute(1337, false))
                .await
                .unwrap()
                .status,
            207
        );
        assert_eq!(
            request(&session, "PUT", "/prepare", prepare(13337, json!(25)))
                .await
                .unwrap()
                .status,
            200
        );
        tokio::time::sleep(Duration::from_millis(75)).await;
        assert_eq!(
            request(&session, "PUT", "/characteristics", execute(13337, false))
                .await
                .unwrap()
                .status,
            207
        );

        assert_eq!(
            request(&session, "PUT", "/prepare", prepare(77, json!(1000)))
                .await
                .unwrap()
                .status,
            200
        );
        drop(session);
        let reconnected = hap_pairing::connect(&saved, &controller).await.unwrap();
        assert_eq!(
            request(&reconnected, "PUT", "/characteristics", execute(77, false))
                .await
                .unwrap()
                .status,
            207
        );
        server.shutdown().await.unwrap();
    })
    .await
    .unwrap();
}

fn topology() -> Topology {
    Topology {
        switch_name: "Catalog fixture".into(),
        second_switch: false,
        live: true,
        firmware: "fixture".into(),
        schema: 6,
    }
}

#[tokio::test]
async fn advertisement_matches_pairing_and_config_revision() {
    let temp = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&temp.path().join("state"), topology()).unwrap());
    let address = SocketAddrV4::new(Ipv4Addr::new(192, 168, 56, 2), 51826);
    let record = || service_record(address, "Bridge fixture", &store, store.paired()).unwrap();
    let birth = record();
    assert_eq!(birth.get_fullname(), "Bridge fixture._hap._tcp.local.");
    assert_eq!(birth.get_port(), address.port());
    assert!(
        birth
            .get_addresses()
            .contains(&std::net::IpAddr::V4(*address.ip()))
    );
    for (key, value) in [
        ("id", store.id.as_str()),
        ("sf", "1"),
        ("pv", "1.1"),
        ("ci", "2"),
        ("s#", "1"),
        ("c#", "1"),
    ] {
        assert_eq!(birth.get_property_val_str(key), Some(value));
    }
    let hash = STANDARD.encode(hap_crypto::setup_hash(&store.setup_id, &store.id));
    assert_eq!(birth.get_property_val_str("sh"), Some(hash.as_str()));
    let controller = ControllerKeypair::generate(ADMIN_ID.into());
    store
        .add_first(ADMIN_ID.into(), controller.ltpk())
        .await
        .unwrap();
    let paired = record();
    assert_eq!(paired.get_property_val_str("sf"), Some("0"));
    assert_eq!(paired.get_property_val_str("c#"), Some("1"));
    store.refresh_configuration().await.unwrap();
    let refreshed = record();
    assert_eq!(refreshed.get_property_val_str("c#"), Some("2"));
    assert_eq!(
        refreshed.get_property_val_str("id"),
        paired.get_property_val_str("id")
    );
    assert_eq!(
        refreshed.get_property_val_str("sh"),
        paired.get_property_val_str("sh")
    );
}

#[tokio::test]
async fn allocations_survive_rename_removal_reorder_and_restart() {
    let temp = tempfile::tempdir().unwrap();
    let directory = temp.path().join("state");
    let store = Arc::new(Store::open(&directory, topology()).unwrap());
    let device = |key: &str, name: &str| Mapped {
        key: key.into(),
        name: name.into(),
        urn: "urn:miot-spec-v2:device:switch:0:fixture:1".into(),
        capabilities: Vec::new(),
        controls: None,
        airer_light: false,
    };
    let a = || device("a-first", "Shared name");
    let b = || device("a-second", "Shared name");
    let link = Some([1; 16]);
    let first = store.catalog(vec![a(), b()], link, [1; 32]).await.unwrap();
    let ids = |catalog: &std::collections::BTreeMap<u64, Mapped>| {
        catalog
            .iter()
            .map(|(&aid, d)| (d.key.clone(), aid))
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let initial = ids(&first);
    assert_eq!(initial.len(), 2);
    let revision = store.revision();
    assert_eq!(
        ids(&store.catalog(vec![b(), a()], link, [1; 32]).await.unwrap()),
        initial
    );
    assert_eq!(store.revision(), revision);
    let renamed = || device("a-first", "New name");
    let removed = store.catalog(vec![renamed()], link, [2; 32]).await.unwrap();
    assert_eq!(removed[&initial["a-first"]].name, "New name");
    assert!(!removed.contains_key(&initial["a-second"]));
    assert_eq!(store.revision(), revision + 1);
    drop(store);

    let store = Arc::new(Store::open(&directory, topology()).unwrap());
    assert_eq!(store.revision(), revision + 1);
    assert_eq!(store.saved_catalog(link).0.len(), 1);
    assert!(store.saved_catalog(Some([2; 16])).0.is_empty());
    let restored = store
        .catalog(
            vec![b(), renamed(), device("a-third", "Shared name")],
            link,
            [3; 32],
        )
        .await
        .unwrap();
    let restored = ids(&restored);
    assert_eq!(restored["a-first"], initial["a-first"]);
    assert_eq!(restored["a-second"], initial["a-second"]);
    assert!(initial.values().all(|&aid| aid != restored["a-third"]));
}

#[tokio::test]
async fn separating_an_existing_airer_preserves_lift_and_persists_light_identity() {
    use crate::miot::{Capability, ControlGroup, Kind, Property, Role};
    let temp = tempfile::tempdir().unwrap();
    let directory = temp.path().join("state");
    let controller = ControllerKeypair::generate(ADMIN_ID.into());
    let link = Some([1; 16]);
    let property = |siid| Property {
        did: "fixture-airer".into(),
        siid,
        piid: 1,
    };
    let mut airer = Mapped {
        key: "fixture-account/fixture-airer".into(),
        name: "Airer".into(),
        urn: "urn:miot-spec-v2:device:airer:0000A00D:mrbond-m1super:1".into(),
        capabilities: vec![Capability {
            kind: Kind::Light,
            role: Role::Power,
            property: property(3),
            writable: true,
            level: None,
        }],
        controls: Some(ControlGroup::Airer {
            motor: property(2),
            commands: [1, 2, 0],
        }),
        airer_light: false,
    };
    let other_devices = (1..crate::miot::MAX_SELECTION)
        .map(|index| Mapped {
            key: format!("fixture-account/switch-{index}"),
            name: format!("Switch {index}"),
            urn: "urn:miot-spec-v2:device:switch:0:fixture:1".into(),
            capabilities: Vec::new(),
            controls: None,
            airer_light: false,
        })
        .collect::<Vec<_>>();
    let original_store = Arc::new(Store::open(&directory, topology()).unwrap());
    original_store
        .add_first(ADMIN_ID.into(), controller.ltpk())
        .await
        .unwrap();
    let original_bridge_id = original_store.id.clone();
    let combined_aid = *original_store
        .catalog(vec![airer.clone()], link, [1; 32])
        .await
        .unwrap()
        .keys()
        .next()
        .unwrap();
    let original_revision = original_store.revision();
    drop(original_store);

    assert_eq!(
        profile_accessory_count(&crate::miot::Profile {
            capabilities: airer.capabilities.clone(),
            controls: airer.controls.clone(),
        }),
        2
    );
    let light = live::split_airer_light(&mut airer).unwrap();
    assert_eq!(light.key, airer.key);
    assert_eq!(light.capabilities[0].property, property(3));
    assert!(light.controls.is_none());
    assert!(airer.capabilities.is_empty());
    let store = Arc::new(Store::open(&directory, topology()).unwrap());
    let layout = store
        .catalog(
            [light, airer].into_iter().chain(other_devices).collect(),
            link,
            [2; 32],
        )
        .await
        .unwrap();
    assert!(matches!(
        layout[&combined_aid].controls,
        Some(ControlGroup::Airer { .. })
    ));
    let light_aid = *layout
        .iter()
        .find(|(_, device)| device.airer_light)
        .unwrap()
        .0;
    assert_ne!(light_aid, combined_aid);
    assert_eq!(store.revision(), original_revision + 1);
    drop(store);

    let reopened = Store::open(&directory, topology()).unwrap();
    let (restored, _) = reopened.saved_catalog(link);
    assert_eq!(restored.len(), crate::miot::MAX_SELECTION + 1);
    assert!(restored[&light_aid].airer_light);
    assert_eq!(restored[&combined_aid].name, "Airer");
    assert_eq!(reopened.id, original_bridge_id);
    assert!(reopened.paired());
}

#[tokio::test]
async fn mixed_read_and_write_results_report_each_characteristic() {
    let graph = Graph::new(
        Topology {
            live: false,
            second_switch: true,
            ..topology()
        },
        None,
    );
    let mut subscriptions = Subscriptions::new();
    let mut events = graph.changes.subscribe();
    let body = json!({"characteristics":[
        {"aid":2,"iid":8,"value":true,"ev":true,"r":true},
        {"aid":3,"iid":8,"value":"true"},
        {"aid":2,"iid":3,"value":"renamed"},
        {"aid":1,"iid":11,"ev":true},
        {"aid":3,"iid":2,"value":true,"ev":false},
        {"aid":8,"iid":8,"value":true},
    ]});
    let response = graph
        .put(
            body.to_string().as_bytes(),
            &mut subscriptions,
            &mut TimedWrite::default(),
            17,
        )
        .await;
    assert_eq!(response.status, 207);
    assert_eq!(
        serde_json::from_slice::<Value>(&response.body).unwrap(),
        json!({"characteristics":[
            {"aid":2,"iid":8,"status":0,"value":true},
            {"aid":3,"iid":8,"status":-70410},
            {"aid":2,"iid":3,"status":-70404},
            {"aid":1,"iid":11,"status":-70406},
            {"aid":3,"iid":2,"status":-70406},
            {"aid":8,"iid":8,"status":-70409}
        ]})
    );
    let response = graph.get(
        "/characteristics?id=2.8,8.8,3.8&meta=1&perms=1&ev=1&type=1",
        &subscriptions,
        "fixture",
    );
    assert_eq!(response.status, 207);
    let body: Value = serde_json::from_slice(&response.body).unwrap();
    let items = body["characteristics"].as_array().unwrap();
    assert_eq!(
        items[0],
        json!({"aid":2,"iid":8,"status":0,"format":"bool","perms":["pr","pw","ev"],"type":"25","ev":true,"value":true})
    );
    assert_eq!(items[1]["status"], -70409);
    assert_eq!(items[2]["status"], 0);
    assert_eq!(items[2]["value"], false);
    assert_eq!(items[2]["ev"], false);
    let event = events.try_recv().unwrap();
    assert_eq!(
        (event.aid, event.iid, event.source, event.value),
        (2, 8, 17, json!(true))
    );
    assert!(events.try_recv().is_err());
}
