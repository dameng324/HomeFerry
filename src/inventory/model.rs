use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::Error;

const MAX_HOMES: usize = 256;
const MAX_ROOMS: usize = 2048;
const MAX_DEVICES: usize = 2500;
const MAX_PLACEMENTS: usize = 12000;

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(try_from = "WireId")]
struct Id(String);

#[derive(Deserialize)]
#[serde(untagged)]
enum WireId {
    Number(u64),
    Text(String),
}

impl TryFrom<WireId> for Id {
    type Error = &'static str;

    fn try_from(id: WireId) -> Result<Self, Self::Error> {
        let id = match id {
            WireId::Number(id) => id.to_string(),
            WireId::Text(id) => id,
        };
        if id.is_empty()
            || id.len() > 128
            || id.chars().any(|ch| ch.is_control() || ch.is_whitespace())
        {
            return Err("invalid identifier");
        }
        Ok(Self(id))
    }
}

#[derive(Deserialize)]
pub(super) struct HomePage {
    homelist: Option<Vec<HomeWire>>,
    share_home_list: Option<Vec<HomeWire>>,
    #[serde(flatten)]
    pub(super) next: HomeCursor,
}

#[derive(Deserialize)]
pub(super) struct MembershipPage {
    info: Vec<HomeWire>,
    #[serde(flatten)]
    pub(super) next: HomeCursor,
}

#[derive(Deserialize)]
pub(super) struct HomeCursor {
    #[serde(default)]
    pub(super) has_more: bool,
    pub(super) max_id: Option<String>,
}

#[derive(Deserialize)]
struct HomeWire {
    id: Id,
    uid: Option<Id>,
    name: Option<String>,
    roomlist: Option<Vec<RoomWire>>,
    dids: Option<Vec<Id>>,
}

#[derive(Deserialize)]
struct RoomWire {
    id: Id,
    name: Option<String>,
    dids: Option<Vec<Id>>,
}

#[derive(Deserialize)]
pub(super) struct DevicePage {
    #[serde(deserialize_with = "nullable_list")]
    list: Vec<DeviceWire>,
    #[serde(default)]
    pub(super) has_more: bool,
    pub(super) next_start_did: Option<String>,
}

fn nullable_list<'de, D, T>(de: D) -> Result<Vec<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Option::<Vec<T>>::deserialize(de)?.unwrap_or_default())
}

#[derive(Deserialize)]
struct DeviceWire {
    did: Id,
    name: String,
    model: Option<String>,
    spec_type: Option<String>,
    #[serde(rename = "isOnline")]
    online: Option<bool>,
    owner: Option<Owner>,
}

#[derive(Deserialize)]
struct Owner {
    userid: Option<Id>,
}

#[derive(Serialize)]
pub(crate) struct Snapshot {
    pub(crate) region: String,
    #[serde(skip)]
    pub(crate) account_id: Option<String>,
    pub(crate) fetched_at: u64,
    pub(crate) homes: Vec<Home>,
    pub(crate) devices: Vec<Device>,
}

#[derive(Serialize)]
pub(crate) struct Home {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) shared: bool,
    pub(crate) rooms: Vec<Room>,
}

#[derive(Serialize)]
pub(crate) struct Room {
    pub(crate) id: String,
    pub(crate) name: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct Device {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) model: Option<String>,
    pub(crate) spec_type: Option<String>,
    pub(crate) online: Option<bool>,
    pub(crate) directly_shared: bool,
    pub(crate) locations: Vec<Location>,
}

#[derive(Serialize)]
pub(crate) struct Location {
    pub(crate) home_id: String,
    pub(crate) room_id: Option<String>,
}

#[derive(Default)]
struct HomeEntry {
    name: String,
    shared: bool,
    rooms: BTreeMap<Id, RoomEntry>,
    devices: BTreeSet<Id>,
}

#[derive(Default)]
struct RoomEntry {
    name: Option<String>,
    devices: BTreeSet<Id>,
}

#[derive(Default)]
pub(super) struct Builder {
    account_id: Option<Id>,
    homes: BTreeMap<Id, HomeEntry>,
    devices: BTreeMap<Id, DeviceWire>,
}

impl Builder {
    pub(super) fn set_account(&mut self, id: &str) -> Result<(), Error> {
        let id = Id::try_from(WireId::Text(id.to_owned())).map_err(|_| Error::Incomplete)?;
        if self.account_id.as_ref().is_some_and(|owner| owner != &id) {
            return Err(Error::Incomplete);
        }
        self.account_id = Some(id);
        Ok(())
    }

    pub(super) fn homes(&mut self, page: HomePage) -> Result<HomeCursor, Error> {
        if page.homelist.is_none() && page.share_home_list.is_none() {
            return Err(Error::Incomplete);
        }
        for (shared, homes) in [(false, page.homelist), (true, page.share_home_list)] {
            for wire in homes.into_iter().flatten() {
                if !shared && let Some(uid) = &wire.uid {
                    if self
                        .account_id
                        .as_ref()
                        .is_some_and(|previous| previous != uid)
                    {
                        return Err(Error::Incomplete);
                    }
                    self.account_id = Some(uid.clone());
                }
                let name = required_name(wire.name.as_deref().ok_or(Error::Incomplete)?)?;
                let id = wire.id.clone();
                if self.homes.contains_key(&id) {
                    return Err(Error::Incomplete);
                }
                let mut home = HomeEntry {
                    name: name.to_owned(),
                    shared,
                    ..Default::default()
                };
                home.merge(wire)?;
                self.homes.insert(id, home);
            }
        }
        self.check_membership_size()?;
        Ok(page.next)
    }

    pub(super) fn membership(&mut self, page: MembershipPage) -> Result<HomeCursor, Error> {
        for wire in page.info {
            self.homes
                .get_mut(&wire.id)
                .ok_or(Error::Incomplete)?
                .merge(wire)?;
        }
        self.check_membership_size()?;
        Ok(page.next)
    }

    pub(super) fn devices(&mut self, page: DevicePage) -> Result<(bool, Option<String>), Error> {
        for device in page.list {
            required_name(&device.name)?;
            validate_label(device.model.as_deref())?;
            validate_label(device.spec_type.as_deref())?;
            self.devices.entry(device.did.clone()).or_insert(device);
        }
        if self.devices.len() > MAX_DEVICES {
            return Err(Error::Limit);
        }
        Ok((page.has_more, page.next_start_did))
    }

    pub(super) fn missing(&self) -> Vec<String> {
        self.homes
            .values()
            .flat_map(|home| {
                home.devices
                    .iter()
                    .chain(home.rooms.values().flat_map(|room| &room.devices))
            })
            .filter(|id| !self.devices.contains_key(*id))
            .map(|id| id.0.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    fn check_membership_size(&self) -> Result<(), Error> {
        let rooms: usize = self.homes.values().map(|home| home.rooms.len()).sum();
        let placements: usize = self
            .homes
            .values()
            .map(|home| {
                home.devices.len()
                    + home
                        .rooms
                        .values()
                        .map(|room| room.devices.len())
                        .sum::<usize>()
            })
            .sum();
        if self.homes.len() > MAX_HOMES || rooms > MAX_ROOMS || placements > MAX_PLACEMENTS {
            return Err(Error::Limit);
        }
        Ok(())
    }

    pub(super) fn finish(self, region: String, fetched_at: u64) -> Result<Snapshot, Error> {
        if !self.missing().is_empty() {
            return Err(Error::Incomplete);
        }
        let mut locations = BTreeMap::<Id, Vec<Location>>::new();
        let homes = self
            .homes
            .into_iter()
            .map(|(id, home)| {
                let mut placed = BTreeSet::new();
                let rooms = home
                    .rooms
                    .into_iter()
                    .map(|(room_id, room)| {
                        for did in room.devices {
                            locations.entry(did.clone()).or_default().push(Location {
                                home_id: id.0.clone(),
                                room_id: Some(room_id.0.clone()),
                            });
                            placed.insert(did);
                        }
                        Room {
                            id: room_id.0,
                            name: room.name,
                        }
                    })
                    .collect();
                for did in home.devices.difference(&placed) {
                    locations.entry(did.clone()).or_default().push(Location {
                        home_id: id.0.clone(),
                        room_id: None,
                    });
                }
                Home {
                    id: id.0,
                    name: home.name,
                    shared: home.shared,
                    rooms,
                }
            })
            .collect();
        let devices = self
            .devices
            .into_iter()
            .map(|(id, wire)| {
                let locations = locations.remove(&id).unwrap_or_default();
                Device {
                    id: id.0,
                    name: wire.name,
                    model: wire.model,
                    spec_type: wire.spec_type,
                    online: wire.online,
                    directly_shared: locations.is_empty()
                        && wire.owner.and_then(|owner| owner.userid).is_some(),
                    locations,
                }
            })
            .collect();
        Ok(Snapshot {
            region,
            account_id: self.account_id.map(|id| id.0),
            fetched_at,
            homes,
            devices,
        })
    }
}

impl HomeEntry {
    fn merge(&mut self, wire: HomeWire) -> Result<(), Error> {
        if let Some(name) = wire.name
            && name != self.name
        {
            return Err(Error::Incomplete);
        }
        self.devices.extend(wire.dids.into_iter().flatten());
        for room in wire.roomlist.into_iter().flatten() {
            validate_label(room.name.as_deref())?;
            let entry = self.rooms.entry(room.id).or_default();
            if let Some(name) = room.name {
                if entry
                    .name
                    .as_ref()
                    .is_some_and(|previous| previous != &name)
                {
                    return Err(Error::Incomplete);
                }
                entry.name = Some(name);
            }
            entry.devices.extend(room.dids.into_iter().flatten());
        }
        Ok(())
    }
}

fn required_name(label: &str) -> Result<&str, Error> {
    validate_label(Some(label))?;
    Ok(label)
}

fn validate_label(label: Option<&str>) -> Result<(), Error> {
    if label.is_some_and(|value| value.len() > 512) {
        return Err(Error::Limit);
    }
    Ok(())
}
