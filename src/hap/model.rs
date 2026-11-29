use std::{
    collections::BTreeSet,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use serde::Deserialize;
use serde_json::{Value, json};
use tokio::{sync::broadcast, time::Instant};

use super::{
    live::{CommandResponse, HVAC_MODE_IID, HVAC_TEMP_IID, HVAC_UNITS_IID, Live},
    store::Topology,
    wire::Response,
};

pub(super) const ON_IID: u64 = 8;
const MISSING: i32 = -70409;
const BAD_VALUE: i32 = -70410;
const OUT_OF_RESOURCES: i32 = -70407;
const MAX_BATCH: usize = 256;

pub(super) struct Graph {
    pub(super) changes: broadcast::Sender<Change>,
    pub(super) topology_changed: tokio::sync::watch::Sender<u16>,
    topology: Topology,
    pub(super) live: Option<Live>,
    values: [AtomicBool; 2],
}

#[derive(Clone)]
pub(super) struct Change {
    pub(super) aid: u64,
    pub(super) iid: u64,
    pub(super) value: Value,
    pub(super) source: u64,
}

pub(super) type Subscriptions = BTreeSet<(u64, u64)>;

#[derive(Default)]
pub(super) struct TimedWrite {
    prepared: Option<(u64, Instant)>,
}

#[derive(Deserialize)]
struct Preparation {
    pid: u64,
    ttl: std::num::NonZeroU32,
}

impl TimedWrite {
    pub(super) fn prepare(&mut self, body: &[u8], session: u64) -> Response {
        let Ok(preparation) = serde_json::from_slice::<Preparation>(body) else {
            return Response::json(400, json!({"status": BAD_VALUE}));
        };
        let ttl = Duration::from_millis(u64::from(preparation.ttl.get()));
        self.prepared = Some((preparation.pid, Instant::now() + ttl));
        tracing::debug!(session, "HomeKit timed write prepared");
        Response::json(200, json!({"status": 0}))
    }

    fn consume(&mut self, pid: u64) -> Option<Instant> {
        self.prepared
            .take()
            .filter(|(expected, expires)| pid == *expected && Instant::now() < *expires)
            .map(|(_, expires)| expires)
    }
}

#[derive(Deserialize)]
struct Batch {
    characteristics: Vec<Write>,
    #[serde(default, deserialize_with = "timed_pid")]
    pid: Option<u64>,
}

fn timed_pid<'de, D: serde::Deserializer<'de>>(parser: D) -> Result<Option<u64>, D::Error> {
    u64::deserialize(parser).map(Some)
}
#[derive(Deserialize)]
struct Write {
    aid: u64,
    iid: u64,
    value: Option<Value>,
    ev: Option<bool>,
    #[serde(default)]
    r: bool,
}

impl Graph {
    pub(super) fn new(topology: Topology, live: Option<Live>) -> Self {
        Self {
            topology,
            live,
            values: [const { AtomicBool::new(false) }; 2],
            changes: broadcast::channel(32).0,
            topology_changed: tokio::sync::watch::channel(0).0,
        }
    }

    pub(super) fn count(&self) -> usize {
        self.live
            .as_ref()
            .map_or_else(|| 1 + usize::from(self.topology.second_switch), Live::count)
    }

    pub(super) fn accessories(&self, bridge_id: &str) -> Response {
        let mut accessories = self.catalog(bridge_id);
        let mut unavailable = 0;
        let mut thermostats = 0;
        let mut thermostat_unavailable = 0;
        for service in accessories
            .iter_mut()
            .filter_map(|accessory| accessory["services"].as_array_mut())
            .flatten()
        {
            let thermostat = service["type"] == "4A";
            thermostats += usize::from(thermostat);
            if let Some(characteristics) = service["characteristics"].as_array_mut() {
                for characteristic in characteristics {
                    let readable = characteristic["perms"]
                        .as_array()
                        .is_some_and(|perms| perms.iter().any(|permission| permission == "pr"));
                    if readable && characteristic.get("value").is_none() {
                        characteristic["value"] = Value::Null;
                        unavailable += 1;
                        thermostat_unavailable += usize::from(thermostat);
                    }
                }
            }
        }
        tracing::debug!(
            accessories = accessories.len(),
            unavailable,
            thermostats,
            thermostat_unavailable,
            "HomeKit accessory database serialized"
        );
        Response::json(200, json!({ "accessories": accessories }))
    }

    fn catalog(&self, bridge_id: &str) -> Vec<Value> {
        let mut accessories = vec![
            json!({"aid": 1, "services": [information("HomeFerry", bridge_id), {
                "iid": 10, "type": "A2", "characteristics": [
                    {"iid": 11, "type": "37", "format": "string", "perms": ["pr"], "value": "01.01.00"}
                ]
            }]}),
        ];
        if let Some(live) = &self.live {
            accessories.extend(live.catalog(bridge_id));
            return accessories;
        }
        for (aid, name) in [
            (2, self.topology.switch_name.as_str()),
            (3, "HomeFerry second switch"),
        ] {
            let Some(value) = self.value(aid) else {
                continue;
            };
            accessories.push(json!({"aid": aid, "services": [information(name, &format!("{bridge_id}-{aid}")), {
                "iid": 7, "type": "49", "primary": true, "characteristics": [
                    {"iid": ON_IID, "type": "25", "format": "bool", "perms": ["pr", "pw", "ev"], "value": value.load(Ordering::Relaxed)}
                ]
            }]}));
        }
        accessories
    }

    fn value(&self, aid: u64) -> Option<&AtomicBool> {
        if self.live.is_some() {
            return None;
        }
        match aid {
            2 => Some(&self.values[0]),
            3 if self.topology.second_switch => Some(&self.values[1]),
            _ => None,
        }
    }

    pub(super) fn get(
        &self,
        target: &str,
        subscriptions: &Subscriptions,
        bridge_id: &str,
    ) -> Response {
        let Some(query) = target.split_once('?').map(|(_, query)| query) else {
            return Response::json(400, json!({ "status": BAD_VALUE }));
        };
        let mut parts = url::form_urlencoded::parse(query.as_bytes());
        let Some(list) = parts.find(|(key, _)| key == "id").map(|(_, value)| value) else {
            return Response::json(400, json!({ "status": BAD_VALUE }));
        };
        if list.split(',').count() > MAX_BATCH {
            return Response::json(400, json!({ "status": OUT_OF_RESOURCES }));
        }
        let options: BTreeSet<_> = url::form_urlencoded::parse(query.as_bytes())
            .filter(|(_, value)| value == "1")
            .map(|(key, _)| key)
            .collect();
        let graph = self.catalog(bridge_id);
        let mut result = Vec::new();
        let mut failed = false;
        for key in list.split(',') {
            let Some((aid, iid)) = key.split_once('.').and_then(|(aid, iid)| {
                let parse_id = |part: &str| {
                    part.bytes()
                        .all(|byte| byte.is_ascii_digit())
                        .then(|| part.parse::<u64>().ok())
                        .flatten()
                };
                Some((parse_id(aid)?, parse_id(iid)?))
            }) else {
                return Response::json(400, json!({ "status": BAD_VALUE }));
            };
            let item = catalog_characteristic(&graph, aid, iid);
            let mut entry = json!({"aid": aid, "iid": iid});
            match item {
                Some(item) if !has_permission(item, "pr") => {
                    failed = true;
                    entry["status"] = json!(-70405);
                }
                Some(item) if item.get("value").is_none() => {
                    failed = true;
                    entry["status"] = json!(-70402);
                }
                Some(item) => {
                    entry["value"] = item["value"].clone();
                    if options.contains("type") {
                        entry["type"] = item["type"].clone();
                    }
                    if options.contains("meta") {
                        for key in [
                            "format",
                            "unit",
                            "minValue",
                            "maxValue",
                            "minStep",
                            "valid-values",
                        ] {
                            if let Some(value) = item.get(key) {
                                entry[key] = value.clone();
                            }
                        }
                    }
                    if options.contains("perms") {
                        entry["perms"] = item["perms"].clone();
                    }
                    if options.contains("ev") {
                        entry["ev"] = json!(subscriptions.contains(&(aid, iid)));
                    }
                }
                None => {
                    failed = true;
                    entry["status"] = json!(MISSING);
                }
            }
            result.push(entry);
        }
        if failed {
            for item in &mut result {
                if item.get("status").is_none() {
                    item["status"] = json!(0);
                }
            }
        }
        Response::json(
            if failed { 207 } else { 200 },
            json!({"characteristics": result}),
        )
    }

    pub(super) async fn put(
        &self,
        body: &[u8],
        subscriptions: &mut Subscriptions,
        timed_write: &mut TimedWrite,
        source: u64,
    ) -> Response {
        let Ok(batch) = serde_json::from_slice::<Batch>(body) else {
            return Response::json(400, json!({ "status": BAD_VALUE }));
        };
        if batch.characteristics.is_empty() || batch.characteristics.len() > MAX_BATCH {
            return Response::json(400, json!({ "status": OUT_OF_RESOURCES }));
        }
        let expires = batch.pid.and_then(|pid| timed_write.consume(pid));
        if batch.pid.is_some() && expires.is_none() {
            tracing::debug!(session = source, "HomeKit timed write rejected");
            let rejected: Vec<_> = batch
                .characteristics
                .iter()
                .map(|write| json!({"aid": write.aid, "iid": write.iid, "status": BAD_VALUE}))
                .collect();
            return Response::json(207, json!({"characteristics": rejected}));
        }
        let value_writes = batch
            .characteristics
            .iter()
            .filter(|item| item.value.is_some())
            .count();
        tracing::debug!(
            session = source,
            value_writes,
            timed = batch.pid.is_some(),
            subscription_updates = batch
                .characteristics
                .iter()
                .filter(|item| item.ev.is_some())
                .count(),
            "HomeKit characteristic write batch"
        );
        let mut traced_writes = 0;
        let mut result = Vec::new();
        let mut multi = false;
        let mut live_write = false;
        let mut grouped_results = None;
        let mut fallback_catalog = None;
        for write in &batch.characteristics {
            let mut item = json!({"aid": write.aid, "iid": write.iid});
            let mut returned = None;
            let status = if let Some(live) = &self.live
                && let Some(target) = live.capability(write.aid, write.iid)
            {
                let mut status = 0;
                if write.ev.is_some()
                    && target.as_ref().is_some_and(|target| target.hold_position())
                {
                    status = -70406;
                } else if let Some(value) = write.value.as_ref() {
                    status = if write.iid == HVAC_UNITS_IID && live.is_thermostat(write.aid) {
                        if live.set_display_units(write.aid, value, self, source) {
                            returned = Some(value.clone());
                            0
                        } else {
                            BAD_VALUE
                        }
                    } else if matches!(write.iid, HVAC_MODE_IID | HVAC_TEMP_IID)
                        && live.is_thermostat(write.aid)
                    {
                        if !live_write {
                            live_write = true;
                            let writes: Vec<_> = batch
                                .characteristics
                                .iter()
                                .filter(|item| {
                                    item.aid == write.aid
                                        && matches!(item.iid, HVAC_MODE_IID | HVAC_TEMP_IID)
                                })
                                .filter_map(|item| Some((item.iid, item.value.as_ref()?)))
                                .collect();
                            tracing::info!(
                                mode = writes.iter().any(|(iid, _)| *iid == HVAC_MODE_IID),
                                setpoint = writes.iter().any(|(iid, _)| *iid == HVAC_TEMP_IID),
                                "HomeKit thermostat value request received"
                            );
                            grouped_results = Some((
                                write.aid,
                                group_result(
                                    live.write_thermostat(
                                        write.aid, &writes, self, source, expires,
                                    )
                                    .await,
                                ),
                            ));
                        }
                        let (status, response) = group_response(&grouped_results, write);
                        if status != 0 {
                            tracing::warn!(
                                mode = write.iid == HVAC_MODE_IID,
                                hap_status = status,
                                "HomeKit thermostat value request failed"
                            );
                        }
                        returned = response;
                        status
                    } else if let Some(target) = target {
                        if target.hold_position() && boolean(value) == Some(false) {
                            0
                        } else if target.is_fixed() {
                            if let Some((_, response)) = target.encode(value) {
                                returned = Some(response);
                                0
                            } else {
                                BAD_VALUE
                            }
                        } else if target.is_grouped() {
                            if !live_write {
                                live_write = true;
                                let writes = batch
                                    .characteristics
                                    .iter()
                                    .filter(|item| item.aid == write.aid)
                                    .filter_map(|item| {
                                        let item_value = item.value.as_ref()?;
                                        let candidate = live.capability(item.aid, item.iid)??;
                                        target
                                            .same_service(&candidate)
                                            .then_some((item.iid, candidate, item_value))
                                    })
                                    .collect();
                                grouped_results = Some((
                                    write.aid,
                                    group_result(
                                        live.write_service(writes, self, source, expires).await,
                                    ),
                                ));
                            }
                            let (status, response) = group_response(&grouped_results, write);
                            returned = response;
                            status
                        } else if live_write {
                            -70403
                        } else if let Some((payload, response)) = target.encode(value) {
                            live_write = true;
                            match live.write(target, payload, self, source, expires).await {
                                Ok(()) => {
                                    returned = Some(response);
                                    0
                                }
                                Err(crate::xiaomi::ReadError::Busy) => -70403,
                                Err(crate::xiaomi::ReadError::Offline) => -70402,
                            }
                        } else {
                            BAD_VALUE
                        }
                    } else {
                        -70404
                    };
                } else if write.ev.is_none() {
                    status = BAD_VALUE;
                }
                if status == 0
                    && let Some(enabled) = write.ev
                {
                    subscription(subscriptions, (write.aid, write.iid), enabled);
                }
                status
            } else {
                let catalog = fallback_catalog.get_or_insert_with(|| self.catalog(""));
                self.apply(write, catalog, subscriptions, source)
            };
            if write.value.is_some()
                && traced_writes < 16
                && tracing::enabled!(tracing::Level::INFO)
            {
                traced_writes += 1;
                let catalog = fallback_catalog.get_or_insert_with(|| self.catalog(""));
                let (service, characteristic) = catalog_entry(catalog, write.aid, write.iid)
                    .map(|(service, item)| (service["type"].as_str(), item["type"].as_str()))
                    .unwrap_or_default();
                tracing::info!(
                    session = source,
                    service = service.unwrap_or("unknown"),
                    characteristic = characteristic.unwrap_or("unknown"),
                    hap_status = status,
                    "HomeKit characteristic value write"
                );
            }
            item["status"] = json!(status);
            if status == 0 && write.r {
                if let Some(value) = returned {
                    item["value"] = value;
                } else if write.iid == ON_IID
                    && let Some(value) = self.value(write.aid)
                {
                    item["value"] = json!(value.load(Ordering::Relaxed));
                }
            }
            multi |= status != 0 || write.r;
            result.push(item);
        }
        if multi {
            Response::json(207, json!({ "characteristics": result }))
        } else {
            Response::empty(204)
        }
    }

    fn apply(
        &self,
        write: &Write,
        catalog: &[Value],
        subscriptions: &mut Subscriptions,
        source: u64,
    ) -> i32 {
        let Some(characteristic) = catalog_characteristic(catalog, write.aid, write.iid) else {
            return MISSING;
        };
        if write.ev.is_some()
            && !characteristic["perms"]
                .as_array()
                .is_some_and(|items| items.iter().any(|item| item == "ev"))
        {
            return -70406;
        }
        if write.iid == 2 {
            return if write.value.as_ref().and_then(boolean) == Some(true) {
                0
            } else {
                BAD_VALUE
            };
        }
        let Some(value) = self.value(write.aid).filter(|_| write.iid == ON_IID) else {
            return -70404;
        };
        if let Some(new) = &write.value {
            let Some(new) = boolean(new) else {
                return BAD_VALUE;
            };
            if value.swap(new, Ordering::Relaxed) != new {
                let _ = self.changes.send(Change {
                    aid: write.aid,
                    iid: ON_IID,
                    value: json!(new),
                    source,
                });
            }
        } else if write.ev.is_none() {
            return BAD_VALUE;
        }
        if let Some(enable) = write.ev {
            subscription(subscriptions, (write.aid, write.iid), enable);
        }
        0
    }
}

fn has_permission(characteristic: &Value, permission: &str) -> bool {
    characteristic["perms"]
        .as_array()
        .is_some_and(|items| items.iter().any(|item| item == permission))
}

fn catalog_characteristic(catalog: &[Value], aid: u64, iid: u64) -> Option<&Value> {
    catalog_entry(catalog, aid, iid).map(|(_, item)| item)
}

fn catalog_entry(catalog: &[Value], aid: u64, iid: u64) -> Option<(&Value, &Value)> {
    catalog.iter().find(|item| item["aid"] == aid)?["services"]
        .as_array()?
        .iter()
        .find_map(|service| {
            let item = service["characteristics"]
                .as_array()?
                .iter()
                .find(|item| item["iid"] == iid)?;
            Some((service, item))
        })
}

type GroupResult = Result<Vec<CommandResponse>, i32>;

fn group_result(
    result: Option<Result<Vec<CommandResponse>, crate::xiaomi::ReadError>>,
) -> GroupResult {
    match result {
        Some(Ok(results)) => Ok(results),
        Some(Err(crate::xiaomi::ReadError::Busy)) => Err(-70403),
        Some(Err(crate::xiaomi::ReadError::Offline)) => Err(-70402),
        None => Err(BAD_VALUE),
    }
}

fn group_response(results: &Option<(u64, GroupResult)>, write: &Write) -> (i32, Option<Value>) {
    match results {
        Some((aid, Ok(results))) if *aid == write.aid => {
            match results.iter().find(|item| item.iid == write.iid) {
                Some(item) if item.value.is_some() => (0, item.value.clone()),
                Some(_) => (-70402, None),
                None => (-70403, None),
            }
        }
        Some((aid, Err(status))) if *aid == write.aid => (*status, None),
        _ => (-70403, None),
    }
}

impl Change {
    pub(super) fn response(self) -> Response {
        Response::json(
            200,
            json!({"characteristics": [{"aid": self.aid, "iid": self.iid, "value": self.value}]}),
        )
    }
}

fn boolean(value: &Value) -> Option<bool> {
    value.as_bool().or_else(|| match value.as_u64() {
        Some(0) => Some(false),
        Some(1) => Some(true),
        _ => None,
    })
}

fn subscription(subscriptions: &mut Subscriptions, key: (u64, u64), enabled: bool) {
    if enabled && subscriptions.len() < 512 {
        subscriptions.insert(key);
    }
    if !enabled {
        subscriptions.remove(&key);
    }
}

pub(super) fn information(name: &str, serial: &str) -> Value {
    json!({"iid": 1, "type": "3E", "characteristics": [
        {"iid": 2, "type": "14", "format": "bool", "perms": ["pw"]},
        {"iid": 3, "type": "20", "format": "string", "perms": ["pr"], "value": "HomeFerry"},
        {"iid": 4, "type": "21", "format": "string", "perms": ["pr"], "value": "HomeFerry Synthetic"},
        {"iid": 5, "type": "23", "format": "string", "perms": ["pr"], "value": name},
        {"iid": 6, "type": "30", "format": "string", "perms": ["pr"], "value": serial},
        {"iid": 9, "type": "52", "format": "string", "perms": ["pr"], "value": env!("CARGO_PKG_VERSION")}
    ]})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_write_types_with_accessory_scoped_ids() {
        let catalog = [
            json!({"aid":4,"services":[{"type":"4A","characteristics":[
                {"iid":8,"type":"33"}, {"iid":9,"type":"35"}
            ]}]}),
            json!({"aid":5,"services":[{"type":"43","characteristics":[{"iid":8,"type":"25"}]}]}),
        ];
        for (aid, iid, service_type, characteristic_type) in
            [(4, 8, "4A", "33"), (4, 9, "4A", "35"), (5, 8, "43", "25")]
        {
            let (service, characteristic) = catalog_entry(&catalog, aid, iid).unwrap();
            assert_eq!(service["type"], service_type);
            assert_eq!(characteristic["type"], characteristic_type);
        }
        assert!(catalog_entry(&catalog, 5, 9).is_none());
        assert!(catalog_entry(&catalog, 6, 8).is_none());
    }
}
