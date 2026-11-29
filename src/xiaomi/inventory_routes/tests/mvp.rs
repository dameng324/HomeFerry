use std::net::SocketAddr;
use std::sync::atomic::{AtomicI32, AtomicU8};

use hap_crypto::ControllerKeypair;
use hap_model::{CharacteristicType, ServiceType, parse_accessories};
use hap_pairing::{StoredAccessory, StoredTransport};
use hap_transport::{HapConnection, SecureSession};

use super::*;

mod appliances;
mod bridge_scale;
mod room_devices;

const KINDS: &[&str] = &[
    "switch",
    "outlet",
    "light",
    "temperature-sensor",
    "humidity-sensor",
    "curtain",
    "air-conditioner",
    "fixture-relay.s2",
    "fixture-relay.s3",
];
const RELAY_SPEC: &str = "urn:miot-spec-v2:device:switch:0:fixture-relay:1";
const CLIMATE_SPEC: &str = "urn:miot-spec-v2:device:air-conditioner:0:fixture-climate:1";
const AIRER_SPEC: &str = "urn:miot-spec-v2:device:airer:0000A00D:mrbond-m1super:1";
const BATH_SPEC: &str = "urn:miot-spec-v2:device:bath-heater:0000A028:viomi-v1:1";
const PIN: &str = "246-81-357";
const MEDIA: &str = "application/hap+json";

#[derive(Default)]
struct Provider {
    switch: AtomicBool,
    renamed: AtomicBool,
    omit_switch: AtomicBool,
    humidity: AtomicU8,
    curtain_current: AtomicU8,
    curtain_target: AtomicU8,
    air_active: AtomicBool,
    air_mode: AtomicU8,
    air_target_half_degrees: AtomicU8,
    air_writes: std::sync::Mutex<Vec<u64>>,
    air_reject_piid: AtomicU8,
    include_climate_options: AtomicBool,
    air_fan: AtomicU8,
    air_vertical_swing: AtomicBool,
    air_ambient_unavailable: AtomicBool,
    air_ambient_offset: AtomicI32,
    outlet_active: AtomicBool,
    light_active: AtomicBool,
    light_brightness: AtomicU8,
    light_kelvin: AtomicUsize,
    light_mode: AtomicU8,
    include_basic_light: AtomicBool,
    include_compound: AtomicBool,
    include_room_devices: AtomicBool,
    include_appliances: AtomicBool,
    omit_relay_parent: AtomicBool,
    appliance_operations: std::sync::Mutex<Vec<Value>>,
    room_values: std::sync::Mutex<BTreeMap<(String, u64, u64), Value>>,
    room_writes: std::sync::Mutex<Vec<(String, u64, u64, Value)>>,
    airer_light: AtomicBool,
    bath_light: AtomicBool,
    lift_writes: std::sync::Mutex<Vec<u64>>,
    relay_s3: AtomicBool,
    relay_mode: AtomicU8,
    writes: AtomicUsize,
    reject_writes: AtomicBool,
    offline: AtomicBool,
    stale_switch_read: AtomicBool,
    hold_inventory: AtomicBool,
    release_inventory: Notify,
}

fn urn(kind: &str) -> String {
    format!("urn:miot-spec-v2:device:{kind}:0:fixture:1")
}

async fn spec(
    headers: axum::http::HeaderMap,
    Query(params): Query<BTreeMap<String, String>>,
) -> Json<Value> {
    assert!(headers.get(header::AUTHORIZATION).is_none());
    assert!(headers.get(header::COOKIE).is_none());
    assert!(headers.get("x-client-appid").is_none());
    let ty = &params["type"];
    if ty == appliances::MISSING_SPEC {
        return Json(Value::Null);
    }
    if let Some(response) = appliances::spec(ty) {
        return Json(response);
    }
    if let Some(response) = room_devices::spec(ty) {
        return Json(response);
    }
    if matches!(ty.as_str(), AIRER_SPEC | BATH_SPEC) {
        let light = if ty == AIRER_SPEC { 3 } else { 2 };
        let mut services = vec![
            json!({"iid":light,"type":"urn:miot-spec-v2:service:light:0","properties":[
                {"iid":1,"type":"urn:miot-spec-v2:property:on:0","format":"bool","access":["read","write"]}
            ]}),
        ];
        if ty == AIRER_SPEC {
            services.push(json!({"iid":2,"type":"urn:miot-spec-v2:service:airer:0","properties":[
                {"iid":1,"type":"urn:miot-spec-v2:property:motor-control:0","format":"uint8","access":["write"],"value-list":[
                    {"value":0,"description":"Pause"},{"value":1,"description":"Up"},{"value":2,"description":"Down"}
                ]}
            ]}));
        } else {
            services.push(json!({"iid":3,"type":"urn:miot-spec-v2:service:ptc-bath-heater:0","properties":[
                {"iid":4,"type":"urn:miot-spec-v2:property:heating:0","format":"bool","access":["read","write"]}
            ]}));
        }
        return Json(json!({"type":ty,"services":services}));
    }
    if ty == RELAY_SPEC {
        let properties = json!([
            {"iid":1,"type":"urn:miot-spec-v2:property:on:0","format":"bool","access":["read","write"]},
            {"iid":2,"type":"urn:miot-spec-v2:property:name:0","format":"string","access":["read"]},
            {"iid":3,"type":"urn:miot-spec-v2:property:mode:0","format":"uint8","access":["read","write"],"value-list":[{"value":0,"description":"Wired"},{"value":1,"description":"Wireless"}]}
        ]);
        return Json(json!({"type":ty,"services":[
            {"iid":3,"type":"urn:miot-spec-v2:service:switch:0","properties":properties},
            {"iid":2,"type":"urn:miot-spec-v2:service:switch:0","properties":properties}
        ]}));
    }
    if ty == "urn:miot-spec-v2:device:light:0:basic-fixture:1" {
        return Json(json!({"type":ty,"services":[
            {"iid":2,"type":"urn:miot-spec-v2:service:light:0","properties":[
                {"iid":1,"type":"urn:miot-spec-v2:property:on:0","format":"bool","access":["read","write"]}
            ]}
        ]}));
    }
    if *ty == CLIMATE_SPEC || *ty == urn("air-conditioner") {
        let mut services = vec![
            json!({"iid":2,"type":"urn:miot-spec-v2:service:air-conditioner:0","properties":[
                {"iid":1,"type":"urn:miot-spec-v2:property:on:0","format":"bool","access":["read","write"]},
                {"iid":2,"type":"urn:miot-spec-v2:property:mode:0","format":"uint8","access":["read","write"],"value-list":[{"value":5,"description":"Heat"},{"value":9,"description":"Cool"},{"value":2,"description":"Dry"},{"value":3,"description":"Fan"},{"value":8,"description":"Off"}]},
                {"iid":4,"type":"urn:miot-spec-v2:property:target-temperature:0","format":"float","unit":"celsius","access":["read","write"],"value-range":[5,45,0.5]}
            ]}),
        ];
        let mut ambient = vec![
            json!({"iid":7,"type":"urn:miot-spec-v2:property:temperature:0","format":"float","unit":"celsius","access":["read"]}),
        ];
        if *ty == CLIMATE_SPEC {
            ambient.push(json!({"iid":9,"type":"urn:miot-spec-v2:property:relative-humidity:0","format":"uint8","unit":"percentage","access":["read"]}));
            services.push(json!({"iid":3,"type":"urn:miot-spec-v2:service:fan-control:0","properties":[
                {"iid":2,"type":"urn:miot-spec-v2:property:fan-level:0","format":"uint8","access":["read","write"],"value-list":[{"value":0,"description":"Auto"},{"value":4,"description":"Level4"}]},
                {"iid":5,"type":"urn:miot-spec-v2:property:vertical-swing:0","format":"bool","access":["read","write"]}
            ]}));
        }
        services.push(
            json!({"iid":4,"type":"urn:miot-spec-v2:service:environment:0","properties":ambient}),
        );
        return Json(json!({"type":ty,"services":services}));
    }
    let kind = KINDS.iter().find(|&&kind| urn(kind) == *ty).unwrap();
    let props = match *kind {
        "light" => json!([
            {"iid":1,"type":"urn:miot-spec-v2:property:on:0","format":"bool","access":["read","write"]},
            {"iid":2,"type":"urn:miot-spec-v2:property:brightness:0","format":"uint8","unit":"percentage","access":["read","write"],"value-range":[1,100,1]},
            {"iid":3,"type":"urn:miot-spec-v2:property:mode:0","format":"uint8","access":["read","write"],"value-list":[{"value":1,"description":"Day"},{"value":2,"description":"Night"}]},
            {"iid":4,"type":"urn:miot-spec-v2:property:color-temperature:0","format":"uint32","unit":"kelvin","access":["read","write"],"value-range":[2000,6500,50]}
        ]),
        "curtain" => json!([
            {"iid":3,"type":"urn:miot-spec-v2:property:current-position:0","format":"uint8","unit":"percentage","access":["read"],"value-range":[0,100,1]},
            {"iid":6,"type":"urn:miot-spec-v2:property:status:0","format":"uint8","access":["read"],"value-list":[{"value":0,"description":"Stopped"},{"value":1,"description":"Opening"},{"value":2,"description":"Closing"}]},
            {"iid":7,"type":"urn:miot-spec-v2:property:target-position:0","format":"uint8","unit":"percentage","access":["read","write"],"value-range":[0,100,1]}
        ]),
        "temperature-sensor" => {
            json!([{"iid": 1,"type":"urn:miot-spec-v2:property:temperature:0","format":"float","unit":"celsius","access":["read"]}])
        }
        "humidity-sensor" => {
            json!([{"iid": 1,"type":"urn:miot-spec-v2:property:relative-humidity:0","format":"uint8","unit":"percentage","access":["read"]}])
        }
        _ => {
            json!([{"iid": 1,"type":"urn:miot-spec-v2:property:on:0","format":"bool","access":["read","write","notify"]}])
        }
    };
    Json(
        json!({"type": ty, "services": [{"iid":2,"type": format!("urn:miot-spec-v2:service:{kind}:0"),"properties":props}]}),
    )
}

async fn provider(State(state): State<Arc<Provider>>, request: Request<Body>) -> Response {
    let path = request.uri().path().to_owned();
    if path.ends_with("gethome_merged") && state.hold_inventory.swap(false, SeqCst) {
        state.release_inventory.notified().await;
    }
    let request = fixture_payload(request).await;
    let names = KINDS
        .iter()
        .copied()
        .filter(|id| *id != "switch" || !state.omit_switch.load(SeqCst));
    match path.as_str() {
        "/app/v2/homeroom/gethome_merged" => envelope(
            json!({ "homelist":[{"id":1,"uid":"42","name":"Test home","roomlist":[{"id":9,"name":"Test room","dids":names.collect::<Vec<_>>()}]}]}),
        ),
        "/app/v2/home/device_list_page" => envelope(json!({"list": names.map(|id| {
            let name = if state.renamed.load(SeqCst) && id == "switch" { "renamed switch" } else { id };
            if id.starts_with("fixture-relay.") {
                json!({"did":id,"name":name,"model":"lumi.ctrl_neutral2.v1","spec_type":RELAY_SPEC,"isOnline":true})
            } else if id == "air-conditioner" && state.include_climate_options.load(SeqCst) {
                json!({"did":id,"name":name,"spec_type":CLIMATE_SPEC,"isOnline":true})
            } else { json!({"did":id,"name":name,"spec_type":urn(id),"isOnline":true}) }
        }).chain((!state.omit_relay_parent.load(SeqCst)).then(|| json!({"did":"fixture-relay","name":"Parent relay","model":"lumi.ctrl_neutral2.v1","spec_type":RELAY_SPEC})))
            .chain(state.include_basic_light.load(SeqCst).then(|| json!({"did":"basic-light","name":"Basic light","spec_type":"urn:miot-spec-v2:device:light:0:basic-fixture:1"})))
            .chain(state.include_compound.load(SeqCst).then_some([("airer", AIRER_SPEC), ("bath-heater", BATH_SPEC)]).into_iter().flatten().map(|(id, urn)| json!({"did":id,"name":id,"spec_type":urn})))
            .chain(state.include_room_devices.load(SeqCst).then(room_devices::inventory).into_iter().flatten())
            .chain(state.include_appliances.load(SeqCst).then(appliances::inventory).into_iter().flatten())
            .collect::<Vec<_>>()})),
        "/app/miotspec/prop/get" => {
            assert_eq!(request["datasource"], 1);
            envelope(Value::Array(
                request["params"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|key| {
                        let did = key["did"].as_str().unwrap();
                        let siid = key["siid"].as_u64().unwrap();
                        let piid = key["piid"].as_u64().unwrap();
                        let (code, value) = match (did, siid, piid) {
                            ("switch", 2, 1) if state.offline.load(SeqCst) => (-1, Value::Null),
                            ("switch", 2, 1) if state.stale_switch_read.swap(false, SeqCst) => {
                                (0, json!(false))
                            }
                            ("switch", 2, 1) => (0, json!(state.switch.load(SeqCst))),
                            ("humidity-sensor", 2, 1) => (0, json!(state.humidity.load(SeqCst))),
                            ("temperature-sensor", 2, 1) => (0, json!(21.5)),
                            ("curtain", 2, 3) => (0, json!(state.curtain_current.load(SeqCst))),
                            ("curtain", 2, 6) => (0, json!(0)),
                            ("curtain", 2, 7) => (0, json!(state.curtain_target.load(SeqCst))),
                            ("air-conditioner", 2, 1) => (0, json!(state.air_active.load(SeqCst))),
                            ("air-conditioner", 2, 2) => (0, json!(state.air_mode.load(SeqCst))),
                            ("air-conditioner", 2, 4) => (
                                0,
                                json!(f64::from(state.air_target_half_degrees.load(SeqCst)) / 2.0),
                            ),
                            ("air-conditioner", 3, 2) => (0, json!(state.air_fan.load(SeqCst))),
                            ("air-conditioner", 3, 5) => {
                                (0, json!(state.air_vertical_swing.load(SeqCst)))
                            }
                            ("air-conditioner", 4, 7)
                                if state.air_ambient_unavailable.load(SeqCst) =>
                            {
                                (-1, Value::Null)
                            }
                            ("air-conditioner", 4, 7) => (
                                0,
                                json!(28.0 + f64::from(state.air_ambient_offset.load(SeqCst))),
                            ),
                            ("air-conditioner", 4, 9) => (0, json!(53)),
                            ("outlet", 2, 1) => (0, json!(state.outlet_active.load(SeqCst))),
                            ("light", 2, 1) => (0, json!(state.light_active.load(SeqCst))),
                            ("light", 2, 2) => (0, json!(state.light_brightness.load(SeqCst))),
                            ("light", 2, 3) => (0, json!(state.light_mode.load(SeqCst))),
                            ("light", 2, 4) => (0, json!(state.light_kelvin.load(SeqCst))),
                            ("basic-light", 2, 1) => (0, json!(true)),
                            ("airer", 3, 1) => (0, json!(state.airer_light.load(SeqCst))),
                            ("bath-heater", 2, 1) => (0, json!(state.bath_light.load(SeqCst))),
                            ("fixture-relay", 2, 1) => (0, json!(true)),
                            ("fixture-relay", 3, 1) => (0, json!(state.relay_s3.load(SeqCst))),
                            ("fixture-relay", 2 | 3, 2) => (0, json!(format!("Relay {siid}"))),
                            ("fixture-relay", 2, 3) => (0, json!(0)),
                            ("fixture-relay", 3, 3) => (0, json!(state.relay_mode.load(SeqCst))),
                            (did, _, _)
                                if room_devices::contains(did) || appliances::contains(did) =>
                            {
                                let value = state
                                    .room_values
                                    .lock()
                                    .unwrap()
                                    .get(&(did.into(), siid, piid))
                                    .cloned();
                                (
                                    if value.is_some() { 0 } else { -1 },
                                    value.unwrap_or(Value::Null),
                                )
                            }
                            _ => panic!("unexpected property read"),
                        };
                        json!({"did":did,"siid":siid,"piid":piid,"code":code,"value":value})
                    })
                    .collect(),
            ))
        }
        "/app/miotspec/action" => {
            let params = &request["params"];
            assert_eq!(
                params,
                &json!({"did":"fixture-vacuum","siid":2,"aiid":11,"in":[]})
            );
            state
                .appliance_operations
                .lock()
                .unwrap()
                .push(params.clone());
            let code = if state.reject_writes.load(SeqCst) {
                -1
            } else {
                0
            };
            envelope(json!({"did":"fixture-vacuum","siid":2,"aiid":11,"code":code}))
        }
        "/app/miotspec/prop/set" => {
            let property = &request["params"][0];
            let did = property["did"].as_str().unwrap();
            let piid = property["piid"].as_u64().unwrap();
            let siid = property["siid"].as_u64().unwrap();
            let value = &property["value"];
            if appliances::contains(did) {
                assert!(matches!(
                    (did, siid, piid),
                    ("fixture-curtain", 2, 2 | 7) | ("fixture-vacuum", 2, 3)
                ));
                state
                    .appliance_operations
                    .lock()
                    .unwrap()
                    .push(property.clone());
                state
                    .room_values
                    .lock()
                    .unwrap()
                    .insert((did.into(), siid, piid), value.clone());
                return envelope(json!([{"did":did,"siid":siid,"piid":piid,"code":0}]));
            }
            if room_devices::contains(did) {
                assert!(matches!(
                    (did, siid, piid),
                    ("fan", 2, 1..=3) | ("purifier", 2, 1..=2)
                ));
                state
                    .room_writes
                    .lock()
                    .unwrap()
                    .push((did.into(), siid, piid, value.clone()));
                state
                    .room_values
                    .lock()
                    .unwrap()
                    .insert((did.into(), siid, piid), value.clone());
                return envelope(json!([{"did":did,"siid":siid,"piid":piid,"code":0}]));
            }
            if did == "air-conditioner" && siid == 3 {
                match piid {
                    2 => state
                        .air_fan
                        .store(value.as_u64().unwrap().try_into().unwrap(), SeqCst),
                    5 => state
                        .air_vertical_swing
                        .store(value.as_bool().unwrap(), SeqCst),
                    _ => panic!("unexpected fan-control property write"),
                }
                return envelope(json!([{"did":did,"siid":siid,"piid":piid,"code":0}]));
            }
            match (did, siid, piid) {
                ("airer", 3, 1) => state.airer_light.store(value.as_bool().unwrap(), SeqCst),
                ("bath-heater", 2, 1) => state.bath_light.store(value.as_bool().unwrap(), SeqCst),
                ("airer", 2, 1) => state
                    .lift_writes
                    .lock()
                    .unwrap()
                    .push(value.as_u64().unwrap()),
                _ => (),
            }
            if matches!(did, "airer" | "bath-heater") {
                assert!(matches!(
                    (did, siid, piid),
                    ("airer", 2 | 3, 1) | ("bath-heater", 2, 1)
                ));
                return envelope(json!([{"did":did,"siid":siid,"piid":piid,"code":0}]));
            }
            let channel = if did == "fixture-relay" { 3 } else { 2 };
            assert_eq!(siid, channel);
            if did == "air-conditioner" {
                state.air_writes.lock().unwrap().push(piid);
                if piid == u64::from(state.air_reject_piid.load(SeqCst)) {
                    return envelope(json!([{"did":did,"siid":channel,"piid":piid,"code":-1}]));
                }
            }
            let code = match (did, piid) {
                ("switch", 1) => {
                    state.writes.fetch_add(1, SeqCst);
                    if state.reject_writes.load(SeqCst) {
                        -1
                    } else {
                        state.switch.store(value.as_bool().unwrap(), SeqCst);
                        0
                    }
                }
                ("curtain", 7) => {
                    state
                        .curtain_target
                        .store(value.as_u64().unwrap().try_into().unwrap(), SeqCst);
                    0
                }
                ("air-conditioner", 1) => {
                    state.air_active.store(value.as_bool().unwrap(), SeqCst);
                    0
                }
                ("air-conditioner", 2) => {
                    if state.include_climate_options.load(SeqCst) {
                        assert!(state.air_active.load(SeqCst));
                    }
                    state
                        .air_mode
                        .store(value.as_u64().unwrap().try_into().unwrap(), SeqCst);
                    0
                }
                ("air-conditioner", 4) => {
                    state
                        .air_target_half_degrees
                        .store((value.as_f64().unwrap() * 2.0) as u8, SeqCst);
                    0
                }
                ("outlet", 1) => {
                    state.outlet_active.store(value.as_bool().unwrap(), SeqCst);
                    0
                }
                ("light", 1) => {
                    state.light_active.store(value.as_bool().unwrap(), SeqCst);
                    0
                }
                ("light", 2) => {
                    assert!(state.light_active.load(SeqCst));
                    state
                        .light_brightness
                        .store(value.as_u64().unwrap().try_into().unwrap(), SeqCst);
                    0
                }
                ("light", 3) => {
                    state
                        .light_mode
                        .store(value.as_u64().unwrap().try_into().unwrap(), SeqCst);
                    0
                }
                ("light", 4) => {
                    state
                        .light_kelvin
                        .store(value.as_u64().unwrap().try_into().unwrap(), SeqCst);
                    0
                }
                ("fixture-relay", 1) => {
                    state.relay_s3.store(value.as_bool().unwrap(), SeqCst);
                    0
                }
                ("fixture-relay", 3) => {
                    state
                        .relay_mode
                        .store(value.as_u64().unwrap().try_into().unwrap(), SeqCst);
                    0
                }
                _ => panic!("unexpected property write"),
            };
            envelope(json!([{"did":did,"siid":channel,"piid":piid,"code":code}]))
        }
        _ => panic!("unexpected provider endpoint"),
    }
}

async fn choose(app: &Router, id: &str, selected: bool) {
    let status = tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/api/miot/inventory/select")
                        .header(header::HOST, HOST)
                        .header(header::ORIGIN, ORIGIN)
                        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                        .body(Body::from(format!("id={id}&selected={selected}")))
                        .unwrap(),
                )
                .await
                .unwrap();
            let status = response.status();
            if status != StatusCode::CONFLICT
                || !to_bytes(response.into_body(), 4096)
                    .await
                    .unwrap()
                    .is_empty()
            {
                break status;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
    .await
    .expect("桥接选择操作超时");
    assert_eq!(status, StatusCode::SEE_OTHER);
}

async fn launch(
    settings: &str,
    path: &std::path::Path,
    devices: crate::xiaomi::Devices,
) -> (crate::hap::Handle, SocketAddr) {
    let config = serde_json::from_str(settings).unwrap();
    let (handle, addr) = crate::hap::start(
        config,
        Some(zeroize::Zeroizing::new(PIN.into())),
        path,
        Some(devices),
    )
    .await
    .unwrap();
    (handle, addr.into())
}

async fn topology(session: &SecureSession, count: usize) -> Vec<hap_model::Accessory> {
    loop {
        let result = session
            .request("GET", "/accessories", MEDIA, &[])
            .await
            .unwrap();
        let body = parse_accessories(&result.body).unwrap();
        if body.len() == count {
            return body;
        }
        tokio::time::sleep(Duration::from_millis(80)).await;
    }
}

fn characteristic(
    graph: &[hap_model::Accessory],
    kind: ServiceType,
    characteristic: CharacteristicType,
) -> (u64, u64) {
    graph
        .iter()
        .filter(|accessory| kind != ServiceType::Switch || accessory.services.iter().any(|service| {
            service.service_type == ServiceType::AccessoryInformation && service.characteristics.iter().any(|item| {
                item.char_type == CharacteristicType::Name && matches!(&item.value, Some(hap_model::CharValue::Str(name)) if name == "switch" || name == "renamed switch")
            })
        }))
        .find_map(|a| {
            a.services
                .iter()
                .find(|s| s.service_type == kind)
                .and_then(|s| {
                    s.characteristics
                        .iter()
                        .find(|c| c.char_type == characteristic)
                })
                .map(|c| (a.aid, c.iid))
        })
        .unwrap()
}

async fn put(
    session: &SecureSession,
    pair: (u64, u64),
    key: &str,
    value: impl serde::Serialize,
) -> hap_transport::HapResponse {
    let body = json!({"characteristics":[{"aid":pair.0,"iid":pair.1,key:value}]}).to_string();
    session
        .request("PUT", "/characteristics", MEDIA, body.as_bytes())
        .await
        .unwrap()
}

// brutella/hap server_test.go TestGetValueRequestPartialFailure.
async fn verify_partial_read(
    session: &SecureSession,
    unavailable: (u64, u64),
    readable: (u64, u64),
) {
    let response = session
        .request(
            "GET",
            &format!(
                "/characteristics?id={}.{},{}.{}",
                unavailable.0, unavailable.1, readable.0, readable.1
            ),
            MEDIA,
            &[],
        )
        .await
        .unwrap();
    assert_eq!(response.status, 207);
    let body: Value = serde_json::from_slice(&response.body).unwrap();
    assert_eq!(
        body,
        json!({"characteristics":[
            {"aid":unavailable.0,"iid":unavailable.1,"status":-70402},
            {"aid":readable.0,"iid":readable.1,"value":62.0,"status":0},
        ]})
    );
}

async fn verify_enrollment_catalog(session: &SecureSession, offline: (u64, u64)) {
    let response = session
        .request("GET", "/accessories", MEDIA, &[])
        .await
        .unwrap();
    assert_eq!(response.status, 200);
    let database: Value = serde_json::from_slice(&response.body).unwrap();
    let mut reads = Vec::new();
    let mut subscriptions = Vec::new();
    let mut accessory_ids = std::collections::BTreeSet::new();
    for accessory in database["accessories"].as_array().unwrap() {
        let aid = accessory["aid"].as_u64().unwrap();
        assert!(aid > 0 && accessory_ids.insert(aid));
        let services = accessory["services"].as_array().unwrap();
        assert_eq!(
            services
                .iter()
                .filter(|service| service["type"] == "3E")
                .count(),
            1
        );
        assert_eq!(
            services
                .iter()
                .filter(|service| service["primary"] == true)
                .count(),
            usize::from(aid != 1)
        );
        let mut iids = std::collections::BTreeSet::new();
        for service in services {
            let service_iid = service["iid"].as_u64().unwrap();
            assert!(service_iid > 0 && iids.insert(service_iid));
            for characteristic in service["characteristics"].as_array().unwrap() {
                let iid = characteristic["iid"].as_u64().unwrap();
                assert!(iid > 0 && iids.insert(iid));
                let permissions = characteristic["perms"].as_array().unwrap();
                if permissions.iter().any(|permission| permission == "pr") {
                    let value = characteristic
                        .get("value")
                        .expect("readable characteristic value");
                    if (aid, iid) == offline {
                        assert!(value.is_null());
                    }
                    reads.push(format!("{aid}.{iid}"));
                }
                if permissions.iter().any(|permission| permission == "ev") {
                    subscriptions.push(json!({"aid": aid, "iid": iid, "ev": true}));
                }
            }
        }
    }
    assert!(reads.len() > 16 && subscriptions.len() > 16);
    let response = session
        .request(
            "GET",
            &format!("/characteristics?id={}", reads.join(",")),
            MEDIA,
            &[],
        )
        .await
        .unwrap();
    assert_eq!(response.status, 207);
    let body: Value = serde_json::from_slice(&response.body).unwrap();
    let rows = body["characteristics"].as_array().unwrap();
    assert_eq!(rows.len(), reads.len());
    assert!(
        rows.iter().any(|row| row["aid"] == offline.0
            && row["iid"] == offline.1
            && row["status"] == -70402)
    );
    let body = json!({"characteristics": subscriptions}).to_string();
    let response = session
        .request("PUT", "/characteristics", MEDIA, body.as_bytes())
        .await
        .unwrap();
    assert_eq!(response.status, 204);
}

async fn wait_status(session: &SecureSession, pair: (u64, u64), expected: u16) {
    loop {
        let response = session
            .request(
                "GET",
                &format!("/characteristics?id={}.{}", pair.0, pair.1),
                MEDIA,
                &[],
            )
            .await
            .unwrap();
        if response.status == expected {
            return;
        }
        tokio::time::sleep(Duration::from_millis(80)).await;
    }
}

async fn command(session: &SecureSession, pair: (u64, u64), value: Value) -> i64 {
    loop {
        let response = put(session, pair, "value", &value).await;
        if response.status == 204 {
            return 0;
        }
        assert_eq!(response.status, 207);
        let body: Value = serde_json::from_slice(&response.body).unwrap();
        let status = body["characteristics"][0]["status"].as_i64().unwrap();
        if status != -70403 {
            return status;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

async fn batch_command(session: &SecureSession, actions: &[((u64, u64), Value)]) -> Vec<i64> {
    climate_command_batch(session, actions, false).await
}

async fn climate_command_batch(
    session: &SecureSession,
    actions: &[((u64, u64), Value)],
    timed: bool,
) -> Vec<i64> {
    let chars: Vec<_> = actions
        .iter()
        .map(|&((aid, iid), ref value)| json!({"aid":aid,"iid":iid,"value":value,"r":true}))
        .collect();
    let mut body = json!({"characteristics":chars});
    if timed {
        body["pid"] = json!(55);
    }
    let body = body.to_string();
    loop {
        if timed {
            let prepared = session
                .request("PUT", "/prepare", MEDIA, br#"{"pid":55,"ttl":5000}"#)
                .await
                .unwrap();
            assert_eq!(prepared.status, 200);
            assert_eq!(
                serde_json::from_slice::<Value>(&prepared.body).unwrap(),
                json!({"status":0})
            );
        }
        let response = session
            .request("PUT", "/characteristics", MEDIA, body.as_bytes())
            .await
            .unwrap();
        assert_eq!(response.status, 207);
        let data: Value = serde_json::from_slice(&response.body).unwrap();
        let statuses: Vec<_> = data["characteristics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["status"].as_i64().unwrap())
            .collect();
        if statuses.iter().any(|&status| status != -70403) {
            return statuses;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

async fn verify_controls(
    graph: &[hap_model::Accessory],
    session: &SecureSession,
    observer: &SecureSession,
    events: &mut tokio::sync::mpsc::Receiver<hap_transport::EventNotification>,
    cloud: &Provider,
) -> ((u64, u64), (u64, u64)) {
    use CharacteristicType as C;
    let curtain = |char_type| characteristic(graph, ServiceType::WindowCovering, char_type);
    let air = |char_type| characteristic(graph, ServiceType::Thermostat, char_type);
    let position = curtain(C::CurrentPosition);
    let target = curtain(C::TargetPosition);
    let motion = curtain(C::PositionState);
    let set_mode = air(C::TargetHeatingCoolingState);
    let air_state = air(C::CurrentHeatingCoolingState);
    let temperature = air(C::CurrentTemperature);
    let set_temperature = air(C::TargetTemperature);
    let units = air(C::TemperatureDisplayUnits);
    let accessory = graph
        .iter()
        .find(|accessory| accessory.aid == set_mode.0)
        .unwrap();
    assert!(
        accessory
            .services
            .iter()
            .all(|service| service.service_type != ServiceType::HeaterCooler)
    );
    assert!(graph.iter().all(|accessory| accessory.aid < 8192));
    for pair in [position, motion, air_state, temperature] {
        wait_status(session, pair, 200).await;
    }
    assert_eq!(put(observer, position, "ev", true).await.status, 204);
    cloud.curtain_current.store(36, SeqCst);
    let event = events.recv().await.unwrap();
    let data: Value = serde_json::from_slice(&event.body).unwrap();
    assert_eq!(
        data["characteristics"][0],
        json!({"aid":position.0,"iid":position.1,"value":36})
    );
    assert_eq!(command(session, target, json!(75)).await, 0);
    assert_eq!(cloud.curtain_target.load(SeqCst), 75);
    assert_eq!(command(session, target, json!(101)).await, -70410);
    assert_eq!(command(session, position, json!(10)).await, -70404);
    assert_eq!(command(session, units, json!(1)).await, 0);
    assert_eq!(command(session, units, json!(2)).await, -70410);
    assert_eq!(command(session, set_mode, json!(0)).await, 0);
    assert!(!cloud.air_active.load(SeqCst));
    assert!(cloud.air_writes.lock().unwrap().is_empty());

    // Home can send the temperature first in the same request. Auto from Siri
    // resolves to Cool because 23.7 °C is below the observed 28 °C.
    let actions = [(set_temperature, json!(23.7)), (set_mode, json!(3))];
    assert_eq!(climate_command_batch(session, &actions, true).await, [0, 0]);
    assert!(cloud.air_active.load(SeqCst));
    assert_eq!(cloud.air_mode.load(SeqCst), 9);
    assert_eq!(cloud.air_target_half_degrees.load(SeqCst), 47);
    assert_eq!(
        std::mem::take(&mut *cloud.air_writes.lock().unwrap()),
        [1, 2, 4]
    );
    assert_eq!(command(session, set_temperature, json!(38.5)).await, -70410);
    assert_eq!(command(session, set_mode, json!(4)).await, -70410);
    assert_eq!(command(session, set_mode, json!(2)).await, 0);
    assert!(cloud.air_writes.lock().unwrap().is_empty());

    cloud.air_reject_piid.store(2, SeqCst);
    let heating = [(set_mode, json!(1)), (set_temperature, json!(26))];
    assert_eq!(batch_command(session, &heating).await, [-70402, -70402]);
    assert_eq!(std::mem::take(&mut *cloud.air_writes.lock().unwrap()), [2]);
    assert_eq!(cloud.air_target_half_degrees.load(SeqCst), 47);
    cloud.air_reject_piid.store(4, SeqCst);
    assert_eq!(batch_command(session, &heating).await, [0, -70402]);
    assert_eq!(
        std::mem::take(&mut *cloud.air_writes.lock().unwrap()),
        [2, 4]
    );
    assert_eq!(cloud.air_mode.load(SeqCst), 5);
    cloud.air_reject_piid.store(0, SeqCst);

    assert_eq!(command(session, set_mode, json!(0)).await, 0);
    assert!(!cloud.air_active.load(SeqCst));
    assert_eq!(std::mem::take(&mut *cloud.air_writes.lock().unwrap()), [1]);
    assert_eq!(command(session, set_mode, json!(2)).await, 0);
    assert!(cloud.air_active.load(SeqCst));
    assert_eq!(
        std::mem::take(&mut *cloud.air_writes.lock().unwrap()),
        [1, 2, 4]
    );
    assert_eq!(put(observer, set_mode, "ev", true).await.status, 204);
    // Wait for the accepted cool command to be observed before simulating a physical change.
    loop {
        let response = session
            .request(
                "GET",
                &format!("/characteristics?id={}.{}", set_mode.0, set_mode.1),
                MEDIA,
                &[],
            )
            .await
            .unwrap();
        let data: Value = serde_json::from_slice(&response.body).unwrap();
        if data["characteristics"][0]["value"] == 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    cloud.air_mode.store(5, SeqCst);
    let event = loop {
        let event = events.recv().await.unwrap();
        let data: Value = serde_json::from_slice(&event.body).unwrap();
        let item = &data["characteristics"][0];
        if item["iid"] == set_mode.1 && item["aid"] == set_mode.0 && item["value"] == 1 {
            break item.clone();
        }
    };
    assert_eq!(event["value"], 1);
    let brightness = characteristic(graph, ServiceType::LightBulb, C::Brightness);
    let color = characteristic(graph, ServiceType::LightBulb, C::ColorTemperature);
    let light_power = characteristic(graph, ServiceType::LightBulb, C::On);
    assert_eq!(brightness.0, color.0);
    assert_eq!(brightness.0, light_power.0);
    let invalid = [(light_power, json!(true)), (brightness, json!(101))];
    assert_eq!(batch_command(session, &invalid).await, [-70410, -70410]);
    assert!(!cloud.light_active.load(SeqCst));
    // Reverse the order in the request to exercise power sequencing.
    let light = [
        (brightness, json!(60)),
        (color, json!(250)),
        (light_power, json!(true)),
    ];
    assert_eq!(batch_command(session, &light).await, [0, 0, 0]);
    assert!(cloud.light_active.load(SeqCst));
    assert_eq!(cloud.light_brightness.load(SeqCst), 60);
    assert_eq!(cloud.light_kelvin.load(SeqCst), 4000);
    assert_eq!(command(session, brightness, json!(100)).await, 0);
    assert_eq!(cloud.light_brightness.load(SeqCst), 100);
    let outlet = characteristic(graph, ServiceType::Outlet, C::On);
    let in_use = characteristic(graph, ServiceType::Outlet, C::OutletInUse);
    assert_eq!(command(session, outlet, json!(true)).await, 0);
    assert!(cloud.outlet_active.load(SeqCst));
    assert_eq!(command(session, in_use, json!(false)).await, -70404);
    let read_outlet = session
        .request(
            "GET",
            &format!("/characteristics?id={}.{}", in_use.0, in_use.1),
            MEDIA,
            &[],
        )
        .await
        .unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&read_outlet.body).unwrap()["characteristics"][0]["value"],
        true
    );
    let split = graph.iter().find(|accessory| accessory.services.iter().any(|service| {
        service.characteristics.iter().any(|c| matches!(&c.value, Some(hap_model::CharValue::Str(name)) if name == "fixture-relay.s3"))
    })).unwrap();
    let split_switch = split
        .services
        .iter()
        .find(|service| service.service_type == ServiceType::Switch)
        .unwrap();
    assert_eq!(
        split
            .services
            .iter()
            .filter(|service| service.service_type == ServiceType::Switch)
            .count(),
        1
    );
    let split_on = split_switch
        .characteristics
        .iter()
        .find(|item| item.char_type == C::On)
        .unwrap();
    wait_status(session, (split.aid, split_on.iid), 200).await;
    assert_eq!(
        command(session, (split.aid, split_on.iid), json!(true)).await,
        0
    );
    assert!(cloud.relay_s3.load(SeqCst));
    (target, set_mode)
}

async fn switch_request(app: &Router, path: &str, origin: &str, body: Value) -> Response {
    control_request(app, &format!("switches/{path}"), origin, body).await
}

async fn control_request(app: &Router, path: &str, origin: &str, body: Value) -> Response {
    app.clone()
        .oneshot(
            Request::post(format!("/api/miot/{path}"))
                .header(header::HOST, HOST)
                .header(header::ORIGIN, origin)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap()
}

async fn switch_json(response: Response) -> Value {
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    let bytes = to_bytes(response.into_body(), 8192).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn dashboard_controls_switch_channels_without_homekit_selection() {
    tokio::time::timeout(Duration::from_secs(12), async {
        let cloud = Arc::new(Provider::default());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let root = format!("http://{}", listener.local_addr().unwrap());
        let fake = Router::new().route("/spec", get(spec)).fallback(post(provider)).with_state(cloud.clone());
        let server = tokio::spawn(async move { axum::serve(listener, fake).await.unwrap() });
        let tmp = tempfile::tempdir().unwrap();
        let manage = fixture_management(&root, &tmp.path().join("state"), Duration::from_secs(3));
        let app = &manage.router;
        assert_eq!(switch_request(app, "state", ORIGIN, json!({"id":"switch"})).await.status(), StatusCode::UNAUTHORIZED);
        seed(&manage).await;
        assert_eq!(call(app, "POST", REFRESH).await.status(), StatusCode::NO_CONTENT);
        let ids = json!({"ids":["switch","fixture-relay","fixture-relay.s2","fixture-relay.s3","light","unknown","switch"]});
        let cards = switch_json(switch_request(app, "power", ORIGIN, ids.clone()).await).await;
        assert_eq!(cards, json!([
            {"id":"switch","primary":2,"channels":1,"on":false},
            {"id":"fixture-relay","primary":2,"channels":2,"on":true},
            {"id":"fixture-relay.s2","primary":2,"channels":1,"on":true},
            {"id":"fixture-relay.s3","primary":3,"channels":1,"on":false}
        ]));
        let combined = switch_json(switch_request(app, "state", ORIGIN, json!({"id":"fixture-relay"})).await).await;
        assert_eq!(combined["channels"][0]["label"], "Relay 2");
        assert_eq!(combined["channels"][1]["mode"]["choices"][1]["value"], 1);
        let power = json!({"id":"fixture-relay.s3","siid":3,"field":"power","value":true});
        assert_eq!(switch_request(app, "write", "http://elsewhere.invalid", power.clone()).await.status(), StatusCode::FORBIDDEN);
        assert_eq!(switch_request(app, "write", ORIGIN, json!({"id":"fixture-relay.s3","siid":2,"field":"power","value":false})).await.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(switch_request(app, "write", ORIGIN, json!({"id":"fixture-relay.s3","siid":3,"field":"mode","value":13})).await.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert!(!cloud.relay_s3.load(SeqCst));
        assert_eq!(switch_request(app, "write", ORIGIN, power).await.status(), StatusCode::NO_CONTENT);
        assert_eq!(switch_request(app, "write", ORIGIN, json!({"id":"fixture-relay.s3","siid":3,"field":"mode","value":1})).await.status(), StatusCode::NO_CONTENT);
        let status = switch_json(switch_request(app, "state", ORIGIN, json!({"id":"fixture-relay.s3"})).await).await;
        assert_eq!(status["channels"].as_array().unwrap().len(), 1);
        assert_eq!(status["channels"][0]["on"], true);
        assert_eq!(status["channels"][0]["mode"]["value"], 1);
        cloud.reject_writes.store(true, SeqCst);
        assert_eq!(switch_request(app, "write", ORIGIN, json!({"id":"switch","siid":2,"field":"power","value":true})).await.status(), StatusCode::BAD_GATEWAY);
        assert_eq!(cloud.writes.load(SeqCst), 1);
        assert!(!cloud.switch.load(SeqCst));
        cloud.reject_writes.store(false, SeqCst);
        let ordinary = json!({"id":"switch","siid":2,"field":"power","value":true});
        assert_eq!(switch_request(app, "write", ORIGIN, ordinary).await.status(), StatusCode::NO_CONTENT);
        // A successful write can be followed by one stale provider observation.
        assert!(cloud.switch.load(SeqCst));
        cloud.stale_switch_read.store(true, SeqCst);
        let first_poll = switch_json(switch_request(app, "power", ORIGIN, json!({"ids":["switch"]})).await).await;
        assert_eq!(first_poll[0]["on"], false);
        let status = switch_json(switch_request(app, "state", ORIGIN, json!({"id":"switch"})).await).await;
        assert_eq!(status["channels"][0]["on"], true);
        cloud.offline.store(true, SeqCst);
        let cards = switch_json(switch_request(app, "power", ORIGIN, ids).await).await;
        assert!(cards[0]["on"].is_null());
        assert_eq!(cards[3]["on"], true);
        server.abort();
    }).await.unwrap();
}

#[tokio::test]
async fn dashboard_controls_light_power_levels_and_mode() {
    tokio::time::timeout(Duration::from_secs(12), async {
        let cloud = Arc::new(Provider::default());
        cloud.include_basic_light.store(true, SeqCst);
        cloud.light_brightness.store(45, SeqCst);
        cloud.light_kelvin.store(3000, SeqCst);
        cloud.light_mode.store(1, SeqCst);
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let root = format!("http://{}", listener.local_addr().unwrap());
        let fake = Router::new()
            .route("/spec", get(spec))
            .fallback(post(provider))
            .with_state(cloud.clone());
        let server = tokio::spawn(async move { axum::serve(listener, fake).await.unwrap() });
        let tmp = tempfile::tempdir().unwrap();
        let manage = fixture_management(&root, &tmp.path().join("state"), Duration::from_secs(3));
        let app = &manage.router;
        seed(&manage).await;
        assert_eq!(
            call(app, "POST", REFRESH).await.status(),
            StatusCode::NO_CONTENT
        );
        let cards = switch_json(
            control_request(
                app,
                "controls/power",
                ORIGIN,
                json!({"ids":["switch","light","basic-light","outlet"]}),
            )
            .await,
        )
        .await;
        assert_eq!(
            cards,
            json!([
                {"id":"switch","primary":2,"channels":1,"on":false},
                {"id":"light","primary":2,"channels":1,"on":false,"brightness":45,"color_temperature":3000},
                {"id":"basic-light","primary":2,"channels":1,"on":true}
            ])
        );
        let initial =
            switch_json(control_request(app, "lights/state", ORIGIN, json!({"id":"light"})).await)
                .await;
        assert_eq!(
            initial["channels"][0]["brightness"],
            json!({"min":1,"max":100,"step":1,"writable":true,"value":45})
        );
        assert_eq!(
            initial["channels"][0]["color_temperature"],
            json!({"min":2000,"max":6500,"step":50,"writable":true,"value":3000})
        );
        let basic = switch_json(
            control_request(app, "lights/state", ORIGIN, json!({"id":"basic-light"})).await,
        )
        .await;
        assert_eq!(
            basic["channels"][0],
            json!({"siid":2,"label":null,"on":true,"mode":null})
        );
        let command = |id, field, value| json!({"id":id,"siid":2,"field":field,"value":value});
        let result = control_request(
            app,
            "switches/write",
            ORIGIN,
            command("light", "power", json!(true)),
        )
        .await;
        assert_eq!(result.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let result = control_request(
            app,
            "lights/write",
            "http://elsewhere.invalid",
            command("light", "power", json!(true)),
        )
        .await;
        assert_eq!(result.status(), StatusCode::FORBIDDEN);
        for (id, field, value) in [
            ("light", "brightness", 101),
            ("light", "color_temperature", 3551),
            ("light", "mode", 3),
            ("basic-light", "brightness", 50),
        ] {
            let result = control_request(
                app,
                "lights/write",
                ORIGIN,
                command(id, field, json!(value)),
            )
            .await;
            assert_eq!(
                result.status(),
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid {field} for {id}"
            );
        }
        assert!(!cloud.light_active.load(SeqCst));
        for (field, value) in [
            ("power", json!(true)),
            ("brightness", json!(67)),
            ("color_temperature", json!(3550)),
            ("mode", json!(2)),
        ] {
            let result =
                control_request(app, "lights/write", ORIGIN, command("light", field, value)).await;
            assert_eq!(result.status(), StatusCode::NO_CONTENT, "valid {field}");
        }
        let updated =
            switch_json(control_request(app, "lights/state", ORIGIN, json!({"id":"light"})).await)
                .await;
        let channel = &updated["channels"][0];
        assert_eq!(channel["on"], true);
        assert_eq!(channel["brightness"]["value"], 67);
        assert_eq!(channel["color_temperature"]["value"], 3550);
        assert_eq!(channel["mode"]["value"], 2);
        server.abort();
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn dashboard_controls_thermostat_native_modes_and_optional_fan() {
    tokio::time::timeout(Duration::from_secs(12), async {
        let cloud = Arc::new(Provider::default());
        cloud.include_climate_options.store(true, SeqCst);
        cloud.air_mode.store(9, SeqCst);
        cloud.air_target_half_degrees.store(46, SeqCst);
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let root = format!("http://{}", listener.local_addr().unwrap());
        let fake = Router::new().route("/spec", get(spec)).fallback(post(provider)).with_state(cloud.clone());
        let server = tokio::spawn(async move { axum::serve(listener, fake).await.unwrap() });
        let tmp = tempfile::tempdir().unwrap();
        let manage = fixture_management(&root, &tmp.path().join("state"), Duration::from_secs(3));
        let app = &manage.router;
        seed(&manage).await;
        assert_eq!(call(app, "POST", REFRESH).await.status(), StatusCode::NO_CONTENT);
        let cards = control_request(app, "controls/power", ORIGIN, json!({"ids":["air-conditioner"]})).await;
        assert_eq!(switch_json(cards).await, json!([{"id":"air-conditioner","primary":2,"channels":1,"on":false}]));

        let status = || async {
            let result = control_request(app, "air-conditioners/state", ORIGIN, json!({"id":"air-conditioner"})).await;
            switch_json(result).await["channels"][0].clone()
        };
        let body = |siid, field, value| json!({"id":"air-conditioner","siid":siid,"field":field,"value":value});
        let send = |siid, field, value| {
            control_request(app, "air-conditioners/write", ORIGIN, body(siid, field, value))
        };
        let take_writes = || std::mem::take(&mut *cloud.air_writes.lock().unwrap());
        let initial = status().await;
        assert_eq!(initial["climate"], json!({
            "temperature":28.0,
            "humidity":53.0,
            "target":{"min":5.0,"max":45.0,"step":0.5,"writable":true,"value":23.0},
            "fan":{"writable":true,"choices":[{"value":0,"name":"Auto"},{"value":4,"name":"Level4"}],"value":0},
            "vertical_swing":{"writable":true,"value":false},
            "horizontal_swing":null
        }));
        assert_eq!(initial["mode"]["value"], 9);
        assert_eq!(initial["mode"]["choices"].as_array().unwrap().len(), 4);
        let result = control_request(app, "air-conditioners/write", "http://elsewhere.invalid", body(2, "mode", json!(5))).await;
        assert_eq!(result.status(), StatusCode::FORBIDDEN);
        let result = control_request(app, "switches/write", ORIGIN, body(2, "power", json!(true))).await;
        assert_eq!(result.status(), StatusCode::UNPROCESSABLE_ENTITY);
        for (siid, field, value) in [
            (2, "mode", json!(0)),
            (2, "mode", json!(8)),
            (2, "target_temperature", json!(23.7)),
            (2, "target_temperature", json!(45.5)),
            (2, "fan", json!(3)),
            (3, "fan", json!(4)),
            (2, "horizontal_swing", json!(true)),
        ] {
            assert_eq!(send(siid, field, value).await.status(), StatusCode::UNPROCESSABLE_ENTITY, "{field}");
        }
        assert!(take_writes().is_empty());
        assert!(!cloud.air_active.load(SeqCst));

        cloud.air_reject_piid.store(1, SeqCst);
        assert_eq!(send(2, "mode", json!(5)).await.status(), StatusCode::BAD_GATEWAY);
        assert_eq!(take_writes(), [1]);
        assert!(!cloud.air_active.load(SeqCst));
        cloud.air_reject_piid.store(2, SeqCst);
        assert_eq!(send(2, "mode", json!(5)).await.status(), StatusCode::BAD_GATEWAY);
        assert_eq!(take_writes(), [1, 2]);
        let partial = status().await;
        assert_eq!(partial["on"], true);
        assert_eq!(partial["mode"]["value"], 9);
        cloud.air_reject_piid.store(0, SeqCst);

        for (field, value) in [
            ("mode", json!(2)),
            ("fan", json!(4)),
            ("vertical_swing", json!(true)),
            ("target_temperature", json!(23.5)),
        ] {
            assert_eq!(send(2, field, value).await.status(), StatusCode::NO_CONTENT, "{field}");
        }
        assert_eq!(take_writes(), [2, 4]);
        cloud.air_ambient_unavailable.store(true, SeqCst);
        let updated = status().await;
        assert_eq!(updated["mode"]["value"], 2);
        assert_eq!(updated["climate"]["fan"]["value"], 4);
        assert_eq!(updated["climate"]["vertical_swing"]["value"], true);
        assert_eq!(updated["climate"]["target"]["value"], 23.5);
        assert_eq!(updated["climate"]["temperature"], Value::Null);
        assert_eq!(send(2, "power", json!(false)).await.status(), StatusCode::NO_CONTENT);
        assert_eq!(take_writes(), [1]);
        assert_eq!(status().await["on"], false);
        server.abort();
    }).await.unwrap();
}

#[tokio::test]
async fn compound_device_lights_and_airer_covering_use_distinct_properties() {
    tokio::time::timeout(Duration::from_secs(20), async {
        let cloud = Arc::new(Provider::default());
        cloud.include_compound.store(true, SeqCst);
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let root = format!("http://{}", listener.local_addr().unwrap());
        let fake = Router::new().route("/spec", get(spec)).fallback(post(provider)).with_state(cloud.clone());
        let provider_task = tokio::spawn(async move { axum::serve(listener, fake).await.unwrap() });
        let directory = tempfile::tempdir().unwrap();
        let dir = directory.path().join("state");
        let manage = fixture_management(&root, &dir, Duration::from_secs(3));
        seed(&manage).await;
        let app = &manage.router;
        assert_eq!(call(app, "POST", REFRESH).await.status(), StatusCode::NO_CONTENT);
        let power = switch_json(control_request(app, "controls/power", ORIGIN, json!({"ids":["airer","bath-heater"]})).await).await;
        assert_eq!(power, json!([
            {"id":"airer","primary":3,"channels":1,"on":false},
            {"id":"bath-heater","primary":2,"channels":1,"on":false}
        ]));
        let airer = switch_json(control_request(app,"airers/state",ORIGIN,json!({"id":"airer"})).await).await;
        assert_eq!(airer["channels"][0]["lift"], true);
        let bath = switch_json(control_request(app,"bath-heaters/state",ORIGIN,json!({"id":"bath-heater"})).await).await;
        assert_eq!(bath, json!({"channels":[{"siid":2,"label":null,"on":false,"mode":null}]}));
        let result = control_request(app,"bath-heaters/write",ORIGIN,json!({"id":"bath-heater","siid":3,"field":"power","value":true})).await;
        assert_eq!(result.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(control_request(app,"bath-heaters/write",ORIGIN,json!({"id":"bath-heater","siid":2,"field":"power","value":true})).await.status(), StatusCode::NO_CONTENT);
        assert!(cloud.bath_light.load(SeqCst));
        for id in ["airer", "bath-heater"] { choose(app, id, true).await; }
        let config = json!({"live":true,"port":0,"spec_url":format!("{root}/spec")}).to_string();
        let (bridge, address) = launch(&config, &dir, manage.devices.clone()).await;
        let published = loop {
            let status = bridge.status_reader().status().map(|status| serde_json::to_value(status).unwrap());
            if let Some(status) = status && status["accessories"] == 3 {
                break status;
            }
            tokio::time::sleep(Duration::from_millis(80)).await;
        };
        assert_eq!(published["published_devices"], json!(["airer", "bath-heater"]));
        let controller = ControllerKeypair::generate("compound-controller".into());
        let (_, session) = hap_pairing::pair(HapConnection::connect(address).await.unwrap(), PIN, &controller).await.unwrap();
        let graph = topology(&session, 4).await;
        use CharacteristicType as C;
        let cover = |ty| characteristic(&graph, ServiceType::WindowCovering, ty);
        let current = cover(C::CurrentPosition);
        let target = cover(C::TargetPosition);
        let pause = cover(C::HoldPosition);
        let rack = graph.iter().find(|a| a.aid == target.0).unwrap();
        let named_accessory = |label: &str| graph.iter().find(|a| {
            a.services.iter().any(|service| service.service_type == ServiceType::AccessoryInformation
                && service.characteristics.iter().any(|item| item.char_type == C::Name
                    && matches!(&item.value, Some(hap_model::CharValue::Str(name)) if name == label)))
        }).unwrap();
        let bath = named_accessory("bath-heater");
        let light = named_accessory("airer 灯");
        assert_eq!(rack.services.len(), 2);
        assert_eq!(light.services.len(), 2);
        assert_ne!(light.aid, rack.aid);
        assert_eq!(bath.services.len(), 2);
        assert!(bath.services.iter().any(|service| service.service_type == ServiceType::LightBulb));
        let rack_light = characteristic(std::slice::from_ref(light), ServiceType::LightBulb, C::On);
        assert_eq!(command(&session, rack_light, json!(true)).await, 0);
        assert!(cloud.airer_light.load(SeqCst));
        assert!(cloud.lift_writes.lock().unwrap().is_empty());
        assert_eq!(command(&session, target, json!(25)).await, -70410);
        assert_eq!(command(&session, target, json!(100)).await, 0);
        let read_position = || async {
            let reply = session.request("GET", &format!("/characteristics?id={}.{}", current.0, current.1), MEDIA, &[]).await.unwrap();
            serde_json::from_slice::<Value>(&reply.body).unwrap()["characteristics"][0]["value"].clone()
        };
        while read_position().await != 100 { tokio::time::sleep(Duration::from_millis(50)).await; }
        loop {
            let result = control_request(app,"airers/write",ORIGIN,json!({"id":"airer","siid":3,"field":"lift","value":"down"})).await;
            if result.status() != StatusCode::CONFLICT {
                assert_eq!(result.status(), StatusCode::NO_CONTENT);
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        while read_position().await != 0 { tokio::time::sleep(Duration::from_millis(50)).await; }
        assert_eq!(command(&session, pause, json!(true)).await, 0);
        while read_position().await != 50 { tokio::time::sleep(Duration::from_millis(50)).await; }
        let read_pause = session.request("GET", &format!("/characteristics?id={}.{}", pause.0, pause.1), MEDIA, &[]).await.unwrap();
        assert_eq!(read_pause.status, 207);
        assert_eq!(serde_json::from_slice::<Value>(&read_pause.body).unwrap()["characteristics"][0]["status"], -70405);
        assert_eq!(cloud.lift_writes.lock().unwrap().as_slice(), [1, 2, 0]);
        bridge.shutdown().await.unwrap();
        manage.drain().await.unwrap();
        provider_task.abort();
    }).await.unwrap();
}

#[tokio::test]
async fn live_bridge_completes_cloud_homekit_round_trip_and_preserves_identity() {
    tokio::time::timeout(Duration::from_secs(35), scenario())
        .await
        .unwrap();
}

async fn verify_range_limits(
    graph: &[hap_model::Accessory],
    session: &SecureSession,
    observer: &SecureSession,
    events: &mut tokio::sync::mpsc::Receiver<hap_transport::EventNotification>,
    cloud: &Provider,
    app: &Router,
) {
    use CharacteristicType as C;
    let color = characteristic(graph, ServiceType::LightBulb, C::ColorTemperature);
    let target = characteristic(graph, ServiceType::Thermostat, C::TargetTemperature);
    let ambient = characteristic(graph, ServiceType::Thermostat, C::CurrentTemperature);
    let same_accessory: Vec<_> = graph
        .iter()
        .filter(|device| device.aid == ambient.0)
        .cloned()
        .collect();
    let sensor = characteristic(
        &same_accessory,
        ServiceType::TemperatureSensor,
        C::CurrentTemperature,
    );
    let read = |(aid, iid)| async move {
        let response = session
            .request(
                "GET",
                &format!("/characteristics?id={aid}.{iid}&meta=1"),
                MEDIA,
                &[],
            )
            .await
            .unwrap();
        assert_eq!(response.status, 200);
        serde_json::from_slice::<Value>(&response.body).unwrap()["characteristics"][0].clone()
    };
    let web = |path, id, field, value| async move {
        loop {
            let result = control_request(
                app,
                path,
                ORIGIN,
                json!({"id":id,"siid":2,"field":field,"value":value}),
            )
            .await;
            if result.status() != StatusCode::CONFLICT {
                assert_eq!(result.status(), StatusCode::NO_CONTENT);
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    };
    assert_eq!(put(observer, color, "ev", true).await.status, 204);
    web("lights/write", "light", "color_temperature", json!(2000)).await;
    web(
        "air-conditioners/write",
        "air-conditioner",
        "target_temperature",
        json!(45),
    )
    .await;
    cloud.air_ambient_offset.store(-36, SeqCst);
    let notification = events.recv().await.unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&notification.body).unwrap()["characteristics"][0],
        json!({"aid":color.0,"iid":color.1,"value":400})
    );
    loop {
        if read(target).await["value"] == 38.0 && read(ambient).await["value"] == 0.0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    for (pair, min, max, value) in [
        (color, 154.0, 400.0, 400.0),
        (target, 10.0, 38.0, 38.0),
        (ambient, 0.0, 100.0, 0.0),
        (sensor, 0.0, 100.0, 0.0),
    ] {
        let row = read(pair).await;
        assert_eq!(row["minValue"].as_f64(), Some(min));
        assert_eq!(row["maxValue"].as_f64(), Some(max));
        assert_eq!(row["value"].as_f64(), Some(value));
    }
    let response = session
        .request("GET", "/accessories", MEDIA, &[])
        .await
        .unwrap();
    let catalog: Value = serde_json::from_slice(&response.body).unwrap();
    let color_in_catalog = catalog["accessories"]
        .as_array()
        .unwrap()
        .iter()
        .find(|device| device["aid"] == color.0)
        .unwrap()["services"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|service| service["characteristics"].as_array().unwrap())
        .find(|item| item["iid"] == color.1)
        .unwrap();
    assert_eq!(color_in_catalog["maxValue"], 400);
    assert_eq!(color_in_catalog["value"], 400);
    let snapshot = control_request(
        app,
        "air-conditioners/state",
        ORIGIN,
        json!({"id":"air-conditioner"}),
    )
    .await;
    let climate = switch_json(snapshot).await["channels"][0]["climate"].clone();
    assert_eq!(climate["temperature"], -8.0);
    assert_eq!(climate["target"]["value"], 45.0);
    web("lights/write", "light", "color_temperature", json!(2050)).await;
    assert!(
        tokio::time::timeout(Duration::from_millis(600), events.recv())
            .await
            .is_err()
    );
    assert_eq!(command(session, color, json!(401)).await, -70410);
    assert_eq!(cloud.light_kelvin.load(SeqCst), 2050);
    assert_eq!(command(session, color, json!(400)).await, 0);
    assert_eq!(cloud.light_kelvin.load(SeqCst), 2500);
    assert_eq!(command(session, target, json!(38)).await, 0);
    assert_eq!(cloud.air_target_half_degrees.load(SeqCst), 76);
}

async fn wait_for_reconnect(session: &SecureSession) {
    while session
        .request("GET", "/accessories", MEDIA, &[])
        .await
        .is_ok()
    {
        tokio::time::sleep(Duration::from_millis(80)).await;
    }
}

async fn scenario() {
    let cloud = Arc::new(Provider::default());
    cloud.humidity.store(45, SeqCst);
    cloud.air_mode.store(5, SeqCst);
    cloud.air_target_half_degrees.store(46, SeqCst);
    cloud.light_brightness.store(42, SeqCst);
    cloud.light_kelvin.store(4000, SeqCst);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let root = format!("http://{}", listener.local_addr().unwrap());
    let fake = Router::new()
        .route("/spec", get(spec))
        .fallback(post(provider))
        .with_state(cloud.clone());
    let server = tokio::spawn(async move {
        axum::serve(listener, fake).await.unwrap();
    });
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("state");
    let auth = || fixture_management(&root, &dir, Duration::from_secs(10));
    let settings = json!({"live":true,"port":0,"spec_url":format!("{root}/spec")}).to_string();
    let manage = auth();
    seed(&manage).await;
    assert_eq!(
        call(&manage.router, "POST", REFRESH).await.status(),
        StatusCode::NO_CONTENT
    );
    for kind in KINDS.iter().copied().filter(|kind| *kind != "curtain") {
        choose(&manage.router, kind, true).await;
    }
    let (bridge, address) = launch(&settings, &dir, manage.devices.clone()).await;
    while serde_json::to_value(bridge.status_reader().status()).unwrap()["accessories"]
        != KINDS.len() - 1
    {
        tokio::time::sleep(Duration::from_millis(80)).await;
    }
    let controller = ControllerKeypair::generate("921565f7-ffbc-4163-be9d-c2b39d5126f8".into());
    let (pairing, session) = hap_pairing::pair(
        HapConnection::connect(address).await.unwrap(),
        PIN,
        &controller,
    )
    .await
    .unwrap();
    let mut saved = StoredAccessory {
        pairing,
        transport: StoredTransport::Ip { addr: address },
    };
    let initial = topology(&session, KINDS.len()).await;
    assert!(initial.iter().all(|accessory| {
        accessory
            .services
            .iter()
            .all(|service| service.service_type != ServiceType::WindowCovering)
    }));
    choose(&manage.router, "curtain", true).await;
    wait_for_reconnect(&session).await;
    let session = hap_pairing::connect(&saved, &controller).await.unwrap();
    let graph = topology(&session, KINDS.len() + 1).await;
    let switch = characteristic(&graph, ServiceType::Switch, CharacteristicType::On);
    let humidity = characteristic(
        &graph,
        ServiceType::HumiditySensor,
        CharacteristicType::CurrentRelativeHumidity,
    );
    characteristic(
        &graph,
        ServiceType::TemperatureSensor,
        CharacteristicType::CurrentTemperature,
    );
    characteristic(&graph, ServiceType::Outlet, CharacteristicType::On);
    characteristic(&graph, ServiceType::LightBulb, CharacteristicType::On);
    let observer = hap_pairing::connect(&saved, &controller).await.unwrap();
    let mut events = observer.events();
    assert_eq!(put(&observer, switch, "ev", true).await.status, 204);
    assert_eq!(put(&observer, humidity, "ev", true).await.status, 204);
    cloud.humidity.store(62, SeqCst);
    let message = events.recv().await.unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&message.body).unwrap()["characteristics"][0]["value"],
        json!(62.0)
    );
    while put(&session, switch, "value", true).await.status != 204 {
        tokio::time::sleep(Duration::from_millis(60)).await;
    }
    assert!(cloud.switch.load(SeqCst));
    assert_eq!(cloud.writes.load(SeqCst), 1);
    let message = events.recv().await.unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&message.body).unwrap()["characteristics"][0]["value"],
        true
    );
    cloud.reject_writes.store(true, SeqCst);
    loop {
        let response = put(&session, switch, "value", false).await;
        let body: Value = serde_json::from_slice(&response.body).unwrap();
        if body["characteristics"][0]["status"] != -70403 {
            assert_eq!(body["characteristics"][0]["status"], -70402);
            break;
        }
    }
    assert!(cloud.switch.load(SeqCst));
    assert_eq!(cloud.writes.load(SeqCst), 2);
    let controls = verify_controls(&graph, &session, &observer, &mut events, &cloud).await;
    verify_range_limits(
        &graph,
        &session,
        &observer,
        &mut events,
        &cloud,
        &manage.router,
    )
    .await;
    cloud.offline.store(true, SeqCst);
    wait_status(&observer, switch, 207).await;
    verify_partial_read(&session, switch, humidity).await;
    verify_enrollment_catalog(&session, switch).await;
    cloud.offline.store(false, SeqCst);
    wait_status(&observer, switch, 200).await;
    loop {
        let r = call(&manage.router, "POST", REFRESH).await;
        if r.status() == StatusCode::NO_CONTENT {
            break;
        }
        assert_eq!(r.status(), StatusCode::CONFLICT);
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    choose(&manage.router, "switch", false).await;
    // Keep both connections open until the bridge requests a reconnect.
    for old in [&session, &observer] {
        wait_for_reconnect(old).await;
    }
    let refreshed = hap_pairing::connect(&saved, &controller).await.unwrap();
    let without_switch = topology(&refreshed, KINDS.len()).await;
    assert!(without_switch.iter().all(|device| device.aid != switch.0));
    choose(&manage.router, "switch", true).await;
    wait_for_reconnect(&refreshed).await;
    let refreshed = hap_pairing::connect(&saved, &controller).await.unwrap();
    let again = topology(&refreshed, KINDS.len() + 1).await;
    assert_eq!(
        characteristic(&again, ServiceType::Switch, CharacteristicType::On),
        switch
    );
    drop(observer);
    drop(session);
    drop(refreshed);
    bridge.shutdown().await.unwrap();
    manage.drain().await.unwrap();
    drop(manage);
    cloud.renamed.store(true, SeqCst);
    cloud.hold_inventory.store(true, SeqCst);
    let manage = auth();
    let (bridge, address) = launch(&settings, &dir, manage.devices.clone()).await;
    saved.transport = StoredTransport::Ip { addr: address };
    let session = hap_pairing::connect(&saved, &controller).await.unwrap();
    let restarted = topology(&session, KINDS.len() + 1).await;
    assert_eq!(
        characteristic(
            &restarted,
            ServiceType::WindowCovering,
            CharacteristicType::TargetPosition
        ),
        controls.0
    );
    assert_eq!(
        characteristic(
            &restarted,
            ServiceType::Thermostat,
            CharacteristicType::TargetHeatingCoolingState
        ),
        controls.1
    );
    assert_eq!(
        characteristic(&restarted, ServiceType::Switch, CharacteristicType::On),
        switch
    );
    cloud.release_inventory.notify_one();
    wait_for_reconnect(&session).await;
    let session = hap_pairing::connect(&saved, &controller).await.unwrap();
    let response = session
        .request("GET", "/accessories", MEDIA, &[])
        .await
        .unwrap();
    assert!(String::from_utf8_lossy(&response.body).contains("renamed switch"));
    bridge.shutdown().await.unwrap();
    manage.drain().await.unwrap();
    server.abort();
}
