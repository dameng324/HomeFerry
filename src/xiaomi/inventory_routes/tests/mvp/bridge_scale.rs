use super::*;
use std::sync::Mutex;

const DUAL: &str = "urn:miot-spec-v2:device:switch:0000A003:fixture-dual:1";
const RGB: &str = "urn:miot-spec-v2:device:light:0000A001:yeelink-color2:1";
const HUMIDIFIER: &str = "urn:miot-spec-v2:device:humidifier:0000A00E:zhimi-ca4:1";
const HEATER: &str = "urn:miot-spec-v2:device:heater:0000A01A:zhimi-mc2:1";

type PropertyKey = (String, u16, u16);

struct Cloud {
    inventory: BTreeMap<String, String>,
    values: Mutex<BTreeMap<PropertyKey, Value>>,
    writes: Mutex<Vec<(PropertyKey, Value)>>,
}

impl Cloud {
    fn new(inventory: BTreeMap<String, String>) -> Self {
        Self {
            inventory,
            values: Mutex::default(),
            writes: Mutex::default(),
        }
    }

    fn set(&self, id: &str, siid: u16, piid: u16, value: Value) {
        self.values
            .lock()
            .unwrap()
            .insert((id.into(), siid, piid), value);
    }
}

async fn public_spec(
    headers: axum::http::HeaderMap,
    Query(params): Query<BTreeMap<String, String>>,
) -> Json<Value> {
    let model = &params["type"];
    let services = match model.as_str() {
        DUAL => json!([
            {"iid":2,"type":"urn:miot-spec-v2:service:switch:0000780C","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:on:00000006","format":"bool","access":["read","write"]}]},
            {"iid":3,"type":"urn:miot-spec-v2:service:switch:0000780C","properties":[{"iid":1,"type":"urn:miot-spec-v2:property:on:00000006","format":"bool","access":["read","write"]}]}
        ]),
        RGB => {
            json!([{"iid":2,"type":"urn:miot-spec-v2:service:light:00007802:yeelink-color2:1","properties":[
                {"iid":1,"type":"urn:miot-spec-v2:property:on:00000006:yeelink-color2:1","format":"bool","access":["read","write","notify"]},
                {"iid":2,"type":"urn:miot-spec-v2:property:brightness:0000000D:yeelink-color2:1","format":"uint8","access":["read","write","notify"],"unit":"percentage","value-range":[1,100,1]},
                {"iid":3,"type":"urn:miot-spec-v2:property:color-temperature:0000000F:yeelink-color2:1","format":"uint32","access":["read","write","notify"],"unit":"kelvin","value-range":[1700,6500,1]},
                {"iid":4,"type":"urn:miot-spec-v2:property:color:0000000E:yeelink-color2:1","format":"uint32","access":["read","write","notify"],"unit":"rgb","value-range":[1,16777215,1]}
            ]}])
        }
        HUMIDIFIER | HEATER => {
            let doc = if model == HUMIDIFIER {
                include_str!("../../../../../spec/current/xiaomi/0000A00E-humidifier.md")
            } else {
                include_str!("../../../../../spec/current/xiaomi/0000A01A-heater.md")
            };
            let instance = doc
                .lines()
                .find(|line| line.starts_with("{\"type\":"))
                .unwrap();
            return Json(serde_json::from_str(instance).unwrap());
        }
        _ => return super::spec(headers, Query(params)).await,
    };
    Json(json!({"type": model, "services": services}))
}

async fn provider(State(cloud): State<Arc<Cloud>>, request: Request<Body>) -> Response {
    let path = request.uri().path().to_owned();
    let body = fixture_payload(request).await;
    match path.as_str() {
        "/app/v2/homeroom/gethome_merged" => envelope(json!({
            "homelist":[{"id":1,"uid":"42","name":"Fixture home","roomlist":[
                {"id":1,"name":"Fixture room","dids":cloud.inventory.keys().collect::<Vec<_>>()}
            ]}]
        })),
        "/app/v2/home/device_list_page" => envelope(json!({
            "list":cloud.inventory.iter().map(|(id, urn)| {
                json!({"did":id,"name":id,"spec_type":urn,"isOnline":true})
            }).collect::<Vec<_>>()
        })),
        "/app/miotspec/prop/get" => {
            let values = cloud.values.lock().unwrap();
            let batch = body["params"].as_array().unwrap();
            assert!(batch.len() <= 100);
            envelope(Value::Array(batch.iter().map(|entry| {
                let key = property_key(entry);
                let value = values.get(&key).cloned().or_else(|| {
                    (key.2 == 1 && (key.1 == 2 || key.1 == 3)).then_some(Value::Bool(false))
                });
                json!({"did":key.0,"siid":key.1,"piid":key.2,"code":if value.is_some() {0} else {-1},"value":value})
            }).collect()))
        }
        "/app/miotspec/prop/set" => {
            let entry = &body["params"][0];
            let key = property_key(entry);
            cloud.set(&key.0, key.1, key.2, entry["value"].clone());
            cloud
                .writes
                .lock()
                .unwrap()
                .push((key.clone(), entry["value"].clone()));
            envelope(json!([{"did":key.0,"siid":key.1,"piid":key.2,"code":0}]))
        }
        _ => panic!("意外的模拟米家请求 {path}"),
    }
}

fn property_key(entry: &Value) -> PropertyKey {
    (
        entry["did"].as_str().unwrap().into(),
        entry["siid"].as_u64().unwrap() as u16,
        entry["piid"].as_u64().unwrap() as u16,
    )
}

async fn start_provider(cloud: Arc<Cloud>) -> (String, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let root = format!("http://{}", listener.local_addr().unwrap());
    let fake = Router::new()
        .route("/spec", get(public_spec))
        .fallback(post(provider))
        .with_state(cloud);
    let task = tokio::spawn(async move { axum::serve(listener, fake).await.unwrap() });
    (root, task)
}

async fn edit(app: &Router, path: &str, body: Value) -> (StatusCode, Option<Value>) {
    loop {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(path)
                    .header(header::HOST, HOST)
                    .header(header::ORIGIN, ORIGIN)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), 4096).await.unwrap();
        if status != StatusCode::CONFLICT || !bytes.is_empty() {
            return (status, serde_json::from_slice(&bytes).ok());
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}

async fn set_selection(app: &Router, id: &str, selected: bool) -> (StatusCode, Option<Value>) {
    edit(
        app,
        "/api/miot/inventory/selection",
        json!({"id":id,"selected":selected}),
    )
    .await
}

async fn mapping(app: &Router, id: &str, siid: u16, kind: &str, hidden: bool) {
    let result = edit(
        app,
        "/api/miot/inventory/mapping",
        json!({"id":id,"siid":siid,"kind":kind,"hidden":hidden}),
    )
    .await;
    assert_eq!(result, (StatusCode::NO_CONTENT, None));
}

async fn paired(
    bridge: &crate::hap::Handle,
    address: SocketAddr,
    count: usize,
) -> (ControllerKeypair, StoredAccessory, SecureSession) {
    while serde_json::to_value(bridge.status_reader().status()).unwrap()["accessories"] != count - 1
    {
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    let controller = ControllerKeypair::generate("scale-fixture-controller".into());
    let (pairing, session) = hap_pairing::pair(
        HapConnection::connect(address).await.unwrap(),
        PIN,
        &controller,
    )
    .await
    .unwrap();
    let saved = StoredAccessory {
        pairing,
        transport: StoredTransport::Ip { addr: address },
    };
    (controller, saved, session)
}

async fn relink(
    saved: &StoredAccessory,
    controller: &ControllerKeypair,
    previous: &SecureSession,
) -> SecureSession {
    wait_for_reconnect(previous).await;
    hap_pairing::connect(saved, controller).await.unwrap()
}

#[tokio::test]
async fn full_bridge_rejects_overflow_and_publishes_split_airer() {
    tokio::time::timeout(Duration::from_secs(45), async {
        let mut inventory = (0..148).map(|index| (format!("switch-{index:03}"), urn("switch"))).collect::<BTreeMap<_,_>>();
        inventory.insert("switch-000".into(), DUAL.into());
        inventory.insert("airer".into(), AIRER_SPEC.into());
        let (root, server) = start_provider(Arc::new(Cloud::new(inventory))).await;
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state");
        let manage = fixture_management(&root, &state, Duration::from_secs(3));
        seed(&manage).await;
        assert_eq!(call(&manage.router, "POST", REFRESH).await.status(), StatusCode::NO_CONTENT);
        for index in 0..147 {
            assert_eq!(set_selection(&manage.router, &format!("switch-{index:03}"), true).await.0, StatusCode::NO_CONTENT);
        }
        assert_eq!(set_selection(&manage.router, "airer", true).await.0, StatusCode::NO_CONTENT);
        let (status, error) = set_selection(&manage.router, "switch-147", true).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(error, Some(json!({"error":"bridge_accessory_limit_exceeded","current":150,"projected":151,"maximum":150})));
        assert_eq!(
            edit(&manage.router, "/api/miot/inventory/mapping",
                json!({"id":"switch-000","siid":2,"kind":"outlet","hidden":false})).await,
            (status, error)
        );
        let config = json!({"live":true,"port":0,"spec_url":format!("{root}/spec")}).to_string();
        let (bridge, address) = launch(&config, &state, manage.devices.clone()).await;
        let (controller, saved, session) = paired(&bridge, address, 150).await;
        let full = topology(&session, 150).await;
        assert_eq!(full.iter().map(|accessory| accessory.aid).collect::<std::collections::BTreeSet<_>>().len(), 150);
        assert_eq!(set_selection(&manage.router, "airer", false).await.0, StatusCode::NO_CONTENT);
        let session = relink(&saved, &controller, &session).await;
        topology(&session, 148).await;
        assert_eq!(set_selection(&manage.router, "switch-147", true).await.0, StatusCode::NO_CONTENT);
        let session = relink(&saved, &controller, &session).await;
        topology(&session, 149).await;
        bridge.shutdown().await.unwrap();
        manage.drain().await.unwrap();
        server.abort();
    }).await.unwrap();
}

fn service_controls(
    graph: &[hap_model::Accessory],
    service: ServiceType,
    ty: CharacteristicType,
) -> Vec<(u64, u64)> {
    graph
        .iter()
        .flat_map(|accessory| {
            accessory
                .services
                .iter()
                .filter(|entry| entry.service_type == service)
                .flat_map(|entry| {
                    entry
                        .characteristics
                        .iter()
                        .filter(|entry| entry.char_type == ty)
                })
                .map(|entry| (accessory.aid, entry.iid))
        })
        .collect()
}

#[tokio::test]
async fn relay_edits_preserve_other_channel_and_recover_after_restart() {
    tokio::time::timeout(Duration::from_secs(30), async {
        let cloud = Arc::new(Cloud::new(BTreeMap::from([("dual".into(), DUAL.into())])));
        let (root, server) = start_provider(cloud.clone()).await;
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state");
        let config = json!({"live":true,"port":0,"spec_url":format!("{root}/spec")}).to_string();
        let manage = fixture_management(&root, &state, Duration::from_secs(3));
        seed(&manage).await;
        assert_eq!(
            call(&manage.router, "POST", REFRESH).await.status(),
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            set_selection(&manage.router, "dual", true).await.0,
            StatusCode::NO_CONTENT
        );
        let (bridge, address) = launch(&config, &state, manage.devices.clone()).await;
        let (controller, mut saved, session) = paired(&bridge, address, 2).await;
        let graph = topology(&session, 2).await;
        use {
            CharacteristicType::On,
            ServiceType::{LightBulb, Switch},
        };
        let [left, right] = service_controls(&graph, Switch, On).try_into().unwrap();
        assert_eq!(left.0, right.0);
        mapping(&manage.router, "dual", 2, "lightbulb", false).await;
        let session = relink(&saved, &controller, &session).await;
        let graph = topology(&session, 3).await;
        assert_eq!(service_controls(&graph, Switch, On), [right]);
        let bulb = service_controls(&graph, LightBulb, On)[0];
        assert_ne!(bulb.0, left.0);
        assert_eq!(put(&session, bulb, "value", true).await.status, 204);
        assert_eq!(cloud.values.lock().unwrap()[&("dual".into(), 2, 1)], true);

        mapping(&manage.router, "dual", 2, "lightbulb", false).await;
        assert_eq!(
            service_controls(&topology(&session, 3).await, LightBulb, On),
            [bulb]
        );
        mapping(&manage.router, "dual", 2, "lightbulb", true).await;
        let session = relink(&saved, &controller, &session).await;
        assert_eq!(
            service_controls(&topology(&session, 2).await, Switch, On),
            [right]
        );
        mapping(&manage.router, "dual", 2, "lightbulb", false).await;
        let session = relink(&saved, &controller, &session).await;
        assert_eq!(
            service_controls(&topology(&session, 3).await, LightBulb, On),
            [bulb]
        );
        mapping(&manage.router, "dual", 2, "switch", false).await;
        let session = relink(&saved, &controller, &session).await;
        let graph = topology(&session, 3).await;
        let switches = service_controls(&graph, Switch, On);
        assert!(switches.contains(&right));
        let replacement = *switches.iter().find(|value| **value != right).unwrap();
        assert_ne!(replacement.0, bulb.0);
        assert_ne!(replacement.0, left.0);

        mapping(&manage.router, "dual", 2, "fan", false).await;
        let session = relink(&saved, &controller, &session).await;
        let graph = topology(&session, 3).await;
        assert_eq!(service_controls(&graph, Switch, On), [right]);
        let fan = service_controls(&graph, ServiceType::FanV2, CharacteristicType::Active)[0];
        assert_ne!(fan.0, replacement.0);
        assert_eq!(put(&session, fan, "value", json!(0)).await.status, 204);
        assert_eq!(cloud.values.lock().unwrap()[&("dual".into(), 2, 1)], false);

        mapping(&manage.router, "dual", 2, "lightbulb", false).await;
        drop(session);
        bridge.shutdown().await.unwrap();
        manage.drain().await.unwrap();
        drop(manage);

        let archive = dir.path().join("archive");
        let restored = dir.path().join("restored");
        crate::backup::command(&state, &["backup".into(), archive.as_os_str().to_owned()]).unwrap();
        crate::backup::command(
            &restored,
            &[
                "restore".into(),
                archive.as_os_str().to_owned(),
                "--confirm".into(),
            ],
        )
        .unwrap();
        let state = restored;
        let manage = fixture_management(&root, &state, Duration::from_secs(3));
        let (bridge, address) = launch(&config, &state, manage.devices.clone()).await;
        saved.transport = StoredTransport::Ip { addr: address };
        let mut session = hap_pairing::connect(&saved, &controller).await.unwrap();
        let graph = loop {
            let result = session.request("GET", "/accessories", MEDIA, &[]).await;
            if let Ok(reply) = result {
                let catalog = parse_accessories(&reply.body).unwrap();
                if service_controls(&catalog, LightBulb, On)
                    .iter()
                    .any(|value| value.0 != bulb.0)
                {
                    break catalog;
                }
            } else {
                session = hap_pairing::connect(&saved, &controller).await.unwrap();
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        };
        assert_eq!(service_controls(&graph, Switch, On), [right]);
        assert_ne!(service_controls(&graph, LightBulb, On)[0].0, replacement.0);
        bridge.shutdown().await.unwrap();
        manage.drain().await.unwrap();
        server.abort();
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn public_color_humidifier_and_heater_round_trip_and_notify() {
    tokio::time::timeout(Duration::from_secs(25), async {
        let cloud = Arc::new(Cloud::new(BTreeMap::from([
            ("rgb".into(), RGB.into()),
            ("hum".into(), HUMIDIFIER.into()),
            ("heat".into(), HEATER.into()),
        ])));
        for (id, values) in [
            (
                "rgb",
                vec![
                    (2, 1, json!(true)),
                    (2, 2, json!(45)),
                    (2, 3, json!(4000)),
                    (2, 4, json!(0xff0000)),
                ],
            ),
            (
                "hum",
                vec![
                    (2, 1, json!(true)),
                    (2, 6, json!(55)),
                    (3, 9, json!(40)),
                    (3, 7, json!(21)),
                ],
            ),
            (
                "heat",
                vec![(2, 1, json!(false)), (2, 5, json!(20)), (4, 7, json!(19))],
            ),
        ] {
            for (siid, piid, value) in values {
                cloud.set(id, siid, piid, value);
            }
        }
        let (root, server) = start_provider(cloud.clone()).await;
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state");
        let manage = fixture_management(&root, &state, Duration::from_secs(3));
        seed(&manage).await;
        assert_eq!(
            call(&manage.router, "POST", REFRESH).await.status(),
            StatusCode::NO_CONTENT
        );
        for id in ["rgb", "hum", "heat"] {
            assert_eq!(
                set_selection(&manage.router, id, true).await.0,
                StatusCode::NO_CONTENT
            );
        }
        let config = json!({"live":true,"port":0,"spec_url":format!("{root}/spec")}).to_string();
        let (bridge, address) = launch(&config, &state, manage.devices.clone()).await;
        let (controller, saved, session) = paired(&bridge, address, 4).await;
        let observer = hap_pairing::connect(&saved, &controller).await.unwrap();
        let graph = topology(&session, 4).await;
        use {CharacteristicType as C, ServiceType as S};
        let hue = characteristic(&graph, S::LightBulb, C::Hue);
        let saturation = characteristic(&graph, S::LightBulb, C::Saturation);
        let humidity = characteristic(
            &graph,
            S::HumidifierDehumidifier,
            C::RelativeHumidityHumidifierThreshold,
        );
        let heating = characteristic(&graph, S::Thermostat, C::TargetHeatingCoolingState);
        let temperature = characteristic(&graph, S::Thermostat, C::TargetTemperature);
        for pair in [hue, saturation, humidity, heating, temperature] {
            wait_status(&session, pair, 200).await;
            assert_eq!(put(&observer, pair, "ev", true).await.status, 204);
        }
        {
            let guard = manage.devices.0.operation.lock().await;
            let reply = session
                .request("PUT", "/prepare", MEDIA, br#"{"pid":777,"ttl":100}"#)
                .await
                .unwrap();
            assert_eq!(reply.status, 200);
            let write =
                json!({"pid":777,"characteristics":[{"aid":heating.0,"iid":heating.1,"value":1}]});
            let reply = session
                .request(
                    "PUT",
                    "/characteristics",
                    MEDIA,
                    write.to_string().as_bytes(),
                )
                .await
                .unwrap();
            assert_eq!(reply.status, 207);
            assert!(cloud.writes.lock().unwrap().is_empty());
            drop(guard);
        }
        let mut notifications = observer.events();
        let values = json!({"characteristics":[
            {"aid":hue.0,"iid":hue.1,"value":120},
            {"aid":saturation.0,"iid":saturation.1,"value":80}
        ]});
        let response = session
            .request(
                "PUT",
                "/characteristics",
                MEDIA,
                values.to_string().as_bytes(),
            )
            .await
            .unwrap();
        assert_eq!(response.status, 204);
        assert_eq!(
            cloud.values.lock().unwrap()[&("rgb".into(), 2, 4)],
            0x33ff33
        );
        assert_eq!(cloud.writes.lock().unwrap().len(), 1);
        assert_eq!(
            put(&session, humidity, "value", json!(65)).await.status,
            204
        );
        assert_eq!(put(&session, heating, "value", json!(1)).await.status, 204);
        assert_eq!(
            put(&session, temperature, "value", json!(24)).await.status,
            204
        );
        let expected = BTreeMap::from([
            (hue, 120.0),
            (saturation, 80.0),
            (humidity, 65.0),
            (heating, 1.0),
            (temperature, 24.0),
        ]);
        let mut observed = BTreeMap::new();
        while observed.len() < expected.len() {
            let event = notifications.recv().await.unwrap();
            let event: Value = serde_json::from_slice(&event.body).unwrap();
            for item in event["characteristics"].as_array().unwrap() {
                let pair = (item["aid"].as_u64().unwrap(), item["iid"].as_u64().unwrap());
                if expected.contains_key(&pair) {
                    observed.insert(pair, item["value"].as_f64().unwrap());
                }
            }
        }
        assert_eq!(observed, expected);
        {
            let values = cloud.values.lock().unwrap();
            assert_eq!(values[&("hum".into(), 2, 6)], 65);
            assert_eq!(values[&("heat".into(), 2, 1)], true);
            assert_eq!(values[&("heat".into(), 2, 5)].as_f64(), Some(24.0));
        }
        bridge.shutdown().await.unwrap();
        manage.drain().await.unwrap();
        server.abort();
    })
    .await
    .unwrap();
}
