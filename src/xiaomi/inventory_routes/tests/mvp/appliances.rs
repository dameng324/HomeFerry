use super::*;

const CURTAIN: &str = "urn:miot-spec-v2:device:curtain:0000A00C:lumi-hmcn01:1";
const VACUUM: &str = "urn:miot-spec-v2:device:vacuum:0000A006:dreame-p2041:1";
pub(super) const MISSING_SPEC: &str = "urn:miot-spec-v2:device:light:0:missing:1";

pub(super) fn inventory() -> impl Iterator<Item = Value> {
    [
        ("fixture-curtain", CURTAIN),
        ("fixture-vacuum", VACUUM),
        ("fixture-missing-spec", MISSING_SPEC),
        (
            "fixture-lock",
            "urn:miot-spec-v2:device:lock:0000A038:fixture:1",
        ),
    ]
    .map(|(id, urn)| json!({"did":id,"name":id,"spec_type":urn}))
    .into_iter()
}

pub(super) fn contains(did: &str) -> bool {
    matches!(did, "fixture-curtain" | "fixture-vacuum")
}

pub(super) fn spec(urn: &str) -> Option<Value> {
    let service = match urn {
        CURTAIN => json!({"iid":2,"type":"urn:miot-spec-v2:service:curtain:0","properties":[
            {"iid":2,"type":"urn:miot-spec-v2:property:motor-control:0","format":"uint8","access":["write"],"value-list":[{"value":4,"description":"Pause"},{"value":7,"description":"Toggle"}]},
            {"iid":3,"type":"urn:miot-spec-v2:property:current-position:0","format":"uint8","access":["read"],"unit":"percentage","value-range":[0,100,1]},
            {"iid":6,"type":"urn:miot-spec-v2:property:status:0","format":"uint8","access":["read"],"value-list":[{"value":1,"description":"Opening"}]},
            {"iid":7,"type":"urn:miot-spec-v2:property:target-position:0","format":"uint8","access":["read","write"],"unit":"percentage","value-range":[0,100,1]}
        ]}),
        VACUUM => json!({"iid":2,"type":"urn:miot-spec-v2:service:vacuum:0","properties":[
            {"iid":3,"type":"urn:miot-spec-v2:property:mode:0","format":"uint8","access":["read","write"],"value-list":[{"value":0,"description":"Standard"},{"value":2,"description":"Turbo"}]}
        ],"actions":[
            {"iid":11,"type":"urn:miot-spec-v2:action:start-sweep:0","in":[],"out":[]},
            {"iid":12,"type":"urn:miot-spec-v2:action:stop-sweeping:0","in":[1],"out":[]}
        ]}),
        _ => return None,
    };
    Some(json!({"type":urn,"services":[service]}))
}

#[tokio::test]
async fn dashboard_routes_curtain_and_appliance_commands_without_homekit() {
    let provider_state = Arc::new(Provider::default());
    provider_state.include_room_devices.store(true, SeqCst);
    provider_state.include_appliances.store(true, SeqCst);
    {
        let mut values = provider_state.room_values.lock().unwrap();
        for (id, piid, value) in [
            ("fixture-curtain", 3, 35),
            ("fixture-curtain", 6, 1),
            ("fixture-curtain", 7, 75),
            ("fixture-vacuum", 3, 0),
        ] {
            values.insert((id.into(), 2, piid), json!(value));
        }
    }
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let root = format!("http://{}", listener.local_addr().unwrap());
    let fake = Router::new()
        .route("/spec", get(super::spec))
        .fallback(post(provider))
        .with_state(provider_state.clone());
    let provider_task = tokio::spawn(async move { axum::serve(listener, fake).await.unwrap() });
    let directory = tempfile::tempdir().unwrap();
    let manage = fixture_management(
        &root,
        &directory.path().join("state"),
        Duration::from_secs(3),
    );
    seed(&manage).await;
    let app = &manage.router;
    assert_eq!(
        call(app, "POST", REFRESH).await.status(),
        StatusCode::NO_CONTENT
    );
    verify_bridge_eligibility(app, &provider_state).await;
    let read = || {
        control_request(
            app,
            "controls/power",
            ORIGIN,
            json!({"ids":["fixture-curtain","fixture-vacuum","protected"],"include_room_state":true}),
        )
    };
    let rows = switch_json(read().await).await;
    assert_eq!(rows.as_array().unwrap().len(), 2);
    let curtain = &rows[0]["appliance"];
    assert_eq!(curtain["fields"]["position"]["value"], 35);
    assert_eq!(curtain["fields"]["status"]["value"], 1);
    assert_eq!(curtain["fields"]["target"]["value"], 75);
    assert_eq!(curtain["fields"]["position"]["writable"], false);
    assert!(curtain["fields"].get("pause").is_none());
    assert_eq!(curtain["commands"], json!({"pause":"暂停"}));
    assert_eq!(
        rows[1]["appliance"]["commands"],
        json!({"start":"开始清扫"})
    );
    let write = |body| control_request(app, "appliances/write", ORIGIN, body);
    for body in [
        json!({"id":"fixture-curtain","operation":"set","field":"target","value":101}),
        json!({"id":"fixture-curtain","operation":"set","field":"target","value":50.5}),
        json!({"id":"fixture-curtain","operation":"set","field":"position","value":0}),
        json!({"id":"fixture-curtain","operation":"command","command":"toggle"}),
        json!({"id":"fixture-vacuum","operation":"command","command":"stop"}),
        json!({"id":"protected","operation":"set","field":"power","value":false}),
    ] {
        assert_eq!(write(body).await.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }
    let target = json!({"id":"fixture-curtain","operation":"set","field":"target","value":65});
    assert_eq!(
        control_request(
            app,
            "appliances/write",
            "http://example.test",
            target.clone()
        )
        .await
        .status(),
        StatusCode::FORBIDDEN
    );
    assert!(
        provider_state
            .appliance_operations
            .lock()
            .unwrap()
            .is_empty()
    );
    for body in [
        target,
        json!({"id":"fixture-curtain","operation":"command","command":"pause"}),
        json!({"id":"fixture-vacuum","operation":"set","field":"mode","value":2}),
    ] {
        assert_eq!(write(body).await.status(), StatusCode::NO_CONTENT);
    }
    let start = json!({"id":"fixture-vacuum","operation":"command","command":"start"});
    assert_eq!(write(start.clone()).await.status(), StatusCode::NO_CONTENT);
    provider_state.reject_writes.store(true, SeqCst);
    assert_eq!(write(start).await.status(), StatusCode::BAD_GATEWAY);
    let after = switch_json(read().await).await;
    assert_eq!(after[0]["appliance"]["fields"]["target"]["value"], 65);
    assert_eq!(after[0]["appliance"]["fields"]["position"]["value"], 35);
    assert_eq!(after[1]["appliance"]["fields"]["mode"]["value"], 2);
    let operations = provider_state.appliance_operations.lock().unwrap().clone();
    assert_eq!(operations.len(), 5);
    assert_eq!(
        operations[0],
        json!({"did":"fixture-curtain","siid":2,"piid":7,"value":65})
    );
    assert_eq!(
        operations[1],
        json!({"did":"fixture-curtain","siid":2,"piid":2,"value":4})
    );
    manage.drain().await.unwrap();
    provider_task.abort();
}

async fn verify_bridge_eligibility(app: &Router, cloud: &Provider) {
    const SELECTION: &str = "/api/miot/inventory/selection";
    let selection = || async { switch_json(call(app, "GET", SELECTION).await).await };
    let choose = |id, selected| async move {
        app.clone()
            .oneshot(
                Request::post(SELECTION)
                    .header(header::HOST, HOST)
                    .header(header::ORIGIN, ORIGIN)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(json!({"id":id,"selected":selected}).to_string()))
                    .unwrap(),
            )
            .await
            .unwrap()
            .status()
    };
    let initial = selection().await;
    assert_eq!(
        initial["capabilities"]["fixture-relay.s3"],
        json!(["switch"])
    );
    assert_eq!(
        initial["previews"]["fixture-relay.s3"],
        json!({"state":"verified","capabilities":["switch"],"accessories":1,
               "channels":[{"hidden":false,"kind":"switch","siid":3}]})
    );
    assert_eq!(
        initial["previews"]["fixture-missing-spec"]["state"],
        "specification_unavailable"
    );
    assert_eq!(initial["previews"]["fixture-lock"]["state"], "unsupported");
    for id in [
        "fixture-lock",
        "fixture-vacuum",
        "fixture-curtain",
        "protected",
    ] {
        assert!(
            !initial["selectable"]
                .as_array()
                .unwrap()
                .contains(&json!(id))
        );
        assert_eq!(choose(id, true).await, StatusCode::BAD_REQUEST);
    }
    assert!(
        !initial["selectable"]
            .as_array()
            .unwrap()
            .contains(&json!("fixture-missing-spec"))
    );
    assert_eq!(
        choose("fixture-missing-spec", true).await,
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(
        choose("fixture-relay.s3", true).await,
        StatusCode::NO_CONTENT
    );
    cloud.omit_relay_parent.store(true, SeqCst);
    assert_eq!(
        call(app, "POST", REFRESH).await.status(),
        StatusCode::NO_CONTENT
    );
    let orphan = selection().await;
    assert_eq!(
        orphan["previews"]["fixture-relay.s3"]["state"],
        "missing_relay_parent"
    );
    assert!(
        orphan["selected"]
            .as_array()
            .unwrap()
            .contains(&json!("fixture-relay.s3"))
    );
    assert!(
        !orphan["selectable"]
            .as_array()
            .unwrap()
            .contains(&json!("fixture-relay.s3"))
    );
    assert_eq!(
        choose("fixture-relay.s3", true).await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        choose("fixture-relay.s3", false).await,
        StatusCode::NO_CONTENT
    );
}
