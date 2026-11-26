use super::*;

const T1: &str = "urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:miaomiaoce-t1:1";
const T9: &str = "urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:miaomiaoce-t9:1";
const CONTACT: &str = "urn:miot-spec-v2:device:magnet-sensor:0000A016:lumi-aq2:1";
const PRESENCE: &str = "urn:miot-spec-v2:device:occupancy-sensor:0000A0BF:xiaomi-03:3";
const FAN: &str = "urn:miot-spec-v2:device:fan:0000A005:dmaker-p8:2";
const PURIFIER: &str = "urn:miot-spec-v2:device:air-purifier:0000A007:zhimi-m2:1";
const OUTLET: &str = "urn:miot-spec-v2:device:outlet:0000A002:lumi-v1:1";
const DEVICES: [(&str, &str); 7] = [
    ("t1", T1),
    ("t9", T9),
    ("contact", CONTACT),
    ("presence", PRESENCE),
    ("fan", FAN),
    ("purifier", PURIFIER),
    ("protected", OUTLET),
];

pub(super) fn inventory() -> impl Iterator<Item = Value> {
    DEVICES
        .into_iter()
        .map(|(id, urn)| json!({"did":id,"name":id,"spec_type":urn}))
}

pub(super) fn contains(did: &str) -> bool {
    DEVICES.iter().any(|(id, _)| *id == did)
}

pub(super) fn spec(ty: &str) -> Option<Value> {
    let property = |iid, name, format, access: &[&str]| json!({"iid":iid,"type":format!("urn:miot-spec-v2:property:{name}:0"),"format":format,"access":access});
    let numeric = |iid, name, unit| {
        let mut data = property(iid, name, "float", &["read"]);
        data["unit"] = json!(unit);
        data
    };
    let enum_property = |iid, name, labels: &[(u8, &str)], access: &[&str]| {
        let mut data = property(iid, name, "uint8", access);
        data["value-list"] = json!(
            labels
                .iter()
                .map(|(code, label)| json!({"value":code,"description":label}))
                .collect::<Vec<_>>()
        );
        data
    };
    let service = |iid, name, props: Vec<Value>| json!({"iid":iid,"type":format!("urn:miot-spec-v2:service:{name}:0"),"properties":props});
    let rw = &["read", "write"];
    let services = match ty {
        T1 | T9 => {
            let (siid, first) = if ty == T1 { (2, 1) } else { (3, 1001) };
            vec![service(
                siid,
                "temperature-humidity-sensor",
                vec![
                    numeric(first, "temperature", "celsius"),
                    numeric(first + 1, "relative-humidity", "percentage"),
                ],
            )]
        }
        CONTACT => vec![service(
            2,
            "magnet-sensor",
            vec![property(1, "contact-state", "bool", &["read"])],
        )],
        PRESENCE => vec![service(
            2,
            "occupancy-sensor",
            vec![
                enum_property(
                    1078,
                    "occupancy-status",
                    &[(0, "No One"), (1, "Has One"), (2, "Quick Check")],
                    &["read"],
                ),
                numeric(1005, "illumination", "lux"),
            ],
        )],
        FAN => vec![service(
            2,
            "fan",
            vec![
                property(1, "on", "bool", rw),
                enum_property(
                    2,
                    "fan-level",
                    &[(1, "Level1"), (2, "Level2"), (3, "Level3")],
                    rw,
                ),
                property(3, "horizontal-swing", "bool", rw),
            ],
        )],
        PURIFIER => {
            let mut particulate = property(2, "pm2.5-density", "float", &["read"]);
            particulate["type"] =
                json!("urn:miot-spec-v2:property:pm2.5-density:00000034:zhimi-m2:1");
            vec![
                service(
                    2,
                    "air-purifier",
                    vec![
                        property(1, "on", "bool", rw),
                        enum_property(2, "mode", &[(0, "Auto"), (1, "Sleep"), (2, "Favorite")], rw),
                    ],
                ),
                service(
                    3,
                    "environment",
                    vec![
                        numeric(1, "relative-humidity", "percentage"),
                        particulate,
                        numeric(3, "temperature", "celsius"),
                    ],
                ),
                service(
                    4,
                    "filter",
                    vec![numeric(1, "filter-life-level", "percentage")],
                ),
            ]
        }
        OUTLET => vec![service(2, "switch", vec![property(1, "on", "bool", rw)])],
        _ => return None,
    };
    Some(json!({"type":ty,"services":services}))
}

#[tokio::test]
async fn room_devices_publish_report_and_control_only_their_declared_properties() {
    tokio::time::timeout(Duration::from_secs(22), scenario())
        .await
        .unwrap();
}

async fn scenario() {
    let cloud = Arc::new(Provider::default());
    cloud.include_room_devices.store(true, SeqCst);
    let set = |id: &str, siid, piid, value| {
        cloud
            .room_values
            .lock()
            .unwrap()
            .insert((id.into(), siid, piid), value);
    };
    set("contact", 2, 1, json!(true));
    set("presence", 2, 1078, json!(0));
    set("presence", 2, 1005, json!(0));
    set("t1", 2, 1, json!(20.8));
    set("t1", 2, 2, json!(50));
    set("t9", 3, 1001, json!(21.4));
    set("t9", 3, 1002, json!(63));
    set("fan", 2, 1, json!(false));
    set("fan", 2, 2, json!(1));
    set("fan", 2, 3, json!(false));
    set("purifier", 2, 1, json!(false));
    set("purifier", 2, 2, json!(1));
    set("purifier", 3, 1, json!(42));
    set("purifier", 3, 2, json!(42));
    set("purifier", 3, 3, json!(23));
    set("purifier", 4, 1, json!(80));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let root = format!("http://{}", listener.local_addr().unwrap());
    let fake = Router::new()
        .route("/spec", get(super::spec))
        .fallback(post(provider))
        .with_state(cloud.clone());
    let provider_task = tokio::spawn(async move { axum::serve(listener, fake).await.unwrap() });
    let directory = tempfile::tempdir().unwrap();
    let dir = directory.path().join("state");
    let manage = fixture_management(&root, &dir, Duration::from_secs(3));
    seed(&manage).await;
    let app = &manage.router;
    assert_eq!(
        call(app, "POST", REFRESH).await.status(),
        StatusCode::NO_CONTENT
    );
    let selection_url = "/api/miot/inventory/selection";
    let response = app
        .clone()
        .oneshot(
            Request::post(selection_url)
                .header(header::HOST, HOST)
                .header(header::ORIGIN, ORIGIN)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"id":"protected","selected":true}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let listed = switch_json(call(app, "GET", selection_url).await).await;
    assert!(
        !listed["selectable"]
            .as_array()
            .unwrap()
            .contains(&json!("protected"))
    );
    let shielded = control_request(
        app,
        "switches/write",
        ORIGIN,
        json!({"id":"protected","siid":2,"on":false}),
    )
    .await;
    assert!(!shielded.status().is_success());
    assert!(cloud.room_writes.lock().unwrap().is_empty());
    verify_dashboard(app, &cloud).await;
    for (id, _) in DEVICES.into_iter().filter(|(id, _)| *id != "protected") {
        choose(app, id, true).await;
    }
    let config = json!({"live":true,"port":0,"spec_url":format!("{root}/spec")}).to_string();
    let (bridge, address) = launch(&config, &dir, manage.devices.clone()).await;
    while !bridge
        .status_reader()
        .status()
        .is_some_and(|status| serde_json::to_value(status).unwrap()["accessories"] == 6)
    {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let controller = ControllerKeypair::generate("room-controller".into());
    let (_, session) = hap_pairing::pair(
        HapConnection::connect(address).await.unwrap(),
        PIN,
        &controller,
    )
    .await
    .unwrap();
    assert_eq!(topology(&session, 7).await.len(), 7);
    let reply = session
        .request("GET", "/accessories", MEDIA, &[])
        .await
        .unwrap();
    let graph: Value = serde_json::from_slice(&reply.body).unwrap();
    let find = |device: &str, service_type: &str, char_type: &str| {
        let accessory = graph["accessories"]
            .as_array()
            .unwrap()
            .iter()
            .find(|accessory| {
                accessory["services"][0]["characteristics"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|item| item["type"] == "23" && item["value"] == device)
            })
            .unwrap();
        let service = accessory["services"]
            .as_array()
            .unwrap()
            .iter()
            .find(|service| service["type"] == service_type)
            .unwrap();
        let item = service["characteristics"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["type"] == char_type)
            .unwrap();
        (
            accessory["aid"].as_u64().unwrap(),
            item["iid"].as_u64().unwrap(),
        )
    };
    let contact = find("contact", "80", "6A");
    let occupancy = find("presence", "86", "71");
    let light = find("presence", "84", "6B");
    wait_value(&session, contact, json!(0)).await;
    wait_value(&session, occupancy, json!(0)).await;
    wait_value(&session, light, json!(0.0001)).await;
    assert_eq!(command(&session, contact, json!(1)).await, -70404);
    set("contact", 2, 1, json!(false));
    set("presence", 2, 1078, json!(2));
    wait_value(&session, contact, json!(1)).await;
    wait_status(&session, occupancy, 207).await;
    set("presence", 2, 1078, json!(1));
    wait_value(&session, occupancy, json!(1)).await;
    for (id, temperature, humidity) in [
        ("t1", 20.8, 50.0),
        ("t9", 21.4, 63.0),
        ("purifier", 23.0, 42.0),
    ] {
        wait_value(&session, find(id, "8A", "11"), json!(temperature)).await;
        wait_value(&session, find(id, "82", "10"), json!(humidity)).await;
    }
    wait_value(&session, find("purifier", "8D", "C6"), json!(42.0)).await;
    wait_value(&session, find("purifier", "8D", "95"), json!(3)).await;
    wait_value(&session, find("purifier", "BA", "AB"), json!(80.0)).await;
    let filter = find("purifier", "BA", "AC");
    wait_value(&session, filter, json!(0)).await;
    set("purifier", 4, 1, json!(0));
    wait_value(&session, filter, json!(1)).await;
    let active = find("fan", "B7", "B0");
    let speed = find("fan", "B7", "29");
    let swing = find("fan", "B7", "B6");
    wait_value(&session, speed, json!(0)).await;
    assert_eq!(
        batch_command(
            &session,
            &[(swing, json!(1)), (speed, json!(64)), (active, json!(1))]
        )
        .await,
        vec![0, 0, 0]
    );
    wait_value(&session, speed, json!(67)).await;
    assert_eq!(command(&session, speed, json!(101)).await, -70410);
    assert_eq!(
        batch_command(&session, &[(speed, json!(0)), (active, json!(1))]).await,
        vec![-70410, -70410]
    );
    assert_eq!(
        batch_command(&session, &[(speed, json!(0)), (active, json!(0))]).await,
        vec![0, 0]
    );
    wait_value(&session, speed, json!(0)).await;
    let active = find("purifier", "BB", "B0");
    let mode = find("purifier", "BB", "A8");
    let current = find("purifier", "BB", "A9");
    wait_value(&session, mode, json!(0)).await;
    assert_eq!(
        batch_command(&session, &[(mode, json!(1)), (active, json!(1))]).await,
        vec![0, 0]
    );
    wait_value(&session, current, json!(2)).await;
    assert_eq!(command(&session, mode, json!(0)).await, 0);
    assert_eq!(
        cloud
            .room_writes
            .lock()
            .unwrap()
            .iter()
            .map(|(did, siid, piid, value)| (did.as_str(), *siid, *piid, value.clone()))
            .collect::<Vec<_>>(),
        vec![
            ("fan", 2, 1, json!(true)),
            ("fan", 2, 3, json!(true)),
            ("fan", 2, 2, json!(2)),
            ("fan", 2, 1, json!(false)),
            ("purifier", 2, 1, json!(true)),
            ("purifier", 2, 2, json!(0)),
            ("purifier", 2, 2, json!(2)),
        ]
    );
    bridge.shutdown().await.unwrap();
    manage.drain().await.unwrap();
    provider_task.abort();
}

async fn verify_dashboard(app: &Router, cloud: &Provider) {
    let body = json!({
        "ids":["contact","presence","t1","t9","fan","purifier","protected","switch","fan"],
        "include_room_state":true,
    });
    let load = || control_request(app, "controls/power", ORIGIN, body.clone());
    let blocked = control_request(app, "controls/power", "http://example.test", body.clone()).await;
    assert_eq!(blocked.status(), StatusCode::FORBIDDEN);
    let legacy = control_request(
        app,
        "controls/power",
        ORIGIN,
        json!({"ids":["fan","protected"]}),
    )
    .await;
    assert_eq!(switch_json(legacy).await, json!([]));
    let values = switch_json(load().await).await;
    let rows: BTreeMap<_, _> = values
        .as_array()
        .unwrap()
        .iter()
        .map(|row| (row["id"].as_str().unwrap(), row))
        .collect();
    assert_eq!(values.as_array().unwrap().len(), 7);
    assert!(!rows.contains_key("protected"));
    assert_eq!(rows["switch"]["on"], false);
    assert_eq!(
        rows["contact"]["room_state"],
        json!({"kind":"contact","open":false})
    );
    assert_eq!(
        rows["presence"]["room_state"],
        json!({"kind":"presence","occupied":false,"illuminance":0.0})
    );
    assert_eq!(
        rows["fan"]["room_state"],
        json!({"kind":"fan","on":false,"level":1,"swing":false})
    );
    assert_eq!(
        rows["purifier"]["room_state"],
        json!({"kind":"purifier","on":false,"mode":"sleep","particulates":42.0,"filter_life":80.0,"temperature":23.0,"humidity":42.0})
    );
    assert_eq!(
        rows["t1"]["room_state"],
        json!({"kind":"climate","temperature":20.8,"humidity":50.0})
    );
    assert_eq!(
        rows["t9"]["room_state"],
        json!({"kind":"climate","temperature":21.4,"humidity":63.0})
    );
    {
        let mut state = cloud.room_values.lock().unwrap();
        state.insert(("presence".into(), 2, 1078), json!(2));
        state.insert(("t9".into(), 3, 1001), json!(-7.3));
        state.remove(&("t9".into(), 3, 1002));
    }
    let partial = switch_json(load().await).await;
    let state = |id: &str| {
        &partial
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == id)
            .unwrap()["room_state"]
    };
    assert_eq!(
        *state("presence"),
        json!({"kind":"presence","occupied":null,"illuminance":0.0})
    );
    assert_eq!(
        *state("t9"),
        json!({"kind":"climate","temperature":-7.3,"humidity":null})
    );
    let mut state = cloud.room_values.lock().unwrap();
    state.insert(("presence".into(), 2, 1078), json!(0));
    state.insert(("t9".into(), 3, 1001), json!(21.4));
    state.insert(("t9".into(), 3, 1002), json!(63));
    assert!(cloud.room_writes.lock().unwrap().is_empty());
}

async fn wait_value(session: &SecureSession, (aid, iid): (u64, u64), expected: Value) {
    loop {
        let reply = session
            .request(
                "GET",
                &format!("/characteristics?id={aid}.{iid}"),
                MEDIA,
                &[],
            )
            .await
            .unwrap();
        let body: Value = serde_json::from_slice(&reply.body).unwrap();
        let value = &body["characteristics"][0]["value"];
        if value == &expected
            || (value.is_number() && expected.is_number() && value.as_f64() == expected.as_f64())
        {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
