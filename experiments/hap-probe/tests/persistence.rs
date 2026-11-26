#![forbid(unsafe_code)]

use std::{error::Error, net::SocketAddr, path::Path, sync::Arc, time::Duration};

use hap_crypto::ControllerKeypair;
use hap_model::{CharValue, CharacteristicType, ServiceType, parse_accessories};
use hap_pairing::pair;
use hap_transport::HapConnection;
use homecore_hap::{
    HapBridge, HapError, HapServerConfig, HapServerHandle, HapServiceRecord, NullAdvertiser,
    PairingStore, start_server,
};
use redb::{Database, ReadableDatabase, ReadableTable, TableDefinition};
use serde_json::json;

const DEVICE_KEY: &str = "synthetic-account/device-01";
const IDS: TableDefinition<&str, (u64, u64, u64)> = TableDefinition::new("switch_ids_v1");

#[tokio::test]
async fn accessory_identity_survives_store_reopen_and_server_startup() -> Result<(), Box<dyn Error>>
{
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("accessory.json");
    let initial = provision_probe_store(&path)?;
    assert!(initial.setup_code.is_some());
    let id = initial.store.accessory_id()?;
    let public_key = initial.store.accessory_public_key()?;
    start_probe_server(initial.store).await?.shutdown().await?;

    let reopened = PairingStore::load_or_create(&path)?;
    assert!(reopened.setup_code.is_none());
    assert_eq!(reopened.store.accessory_id()?, id);
    assert_eq!(reopened.store.accessory_public_key()?, public_key);
    assert!(reopened.store.list()?.is_empty());

    let server = start_probe_server(reopened.store).await?;
    let response = tokio::time::timeout(Duration::from_secs(5), async {
        HapConnection::connect(server.local_addr())
            .await?
            .request("GET", "/accessories", "", &[])
            .await
    })
    .await??;
    assert_eq!(response.status, 470);
    server.shutdown().await?;
    Ok(())
}

#[tokio::test]
#[ignore = "Known authentication failure between the pinned server and client releases"]
async fn independent_controller_can_pair_over_loopback() -> Result<(), Box<dyn Error>> {
    let temp = tempfile::tempdir()?;
    let provisioned = provision_probe_store(&temp.path().join("accessory.json"))?;
    let code = provisioned.setup_code.expect("initial provisioning code");
    let server = start_probe_server(provisioned.store).await?;
    let key = ControllerKeypair::generate("6b6c4194-ef9b-4204-ad7a-7c431f2c5d3b".into());
    let session = tokio::time::timeout(Duration::from_secs(20), async {
        let connection = HapConnection::connect(server.local_addr()).await?;
        let (_, session) = pair(connection, code.expose(), &key).await?;
        Ok::<_, hap_pairing::PairingError>(session)
    })
    .await??;
    let response = tokio::time::timeout(
        Duration::from_secs(5),
        session.request("GET", "/accessories", "", &[]),
    )
    .await??;
    assert_eq!(response.status, 200);
    assert_eq!(parse_accessories(&response.body)?[0].aid, 1);
    drop(session);
    server.shutdown().await?;
    Ok(())
}

fn provision_probe_store(path: &Path) -> Result<homecore_hap::PairingStoreProvisioning, HapError> {
    // The pinned alpha rejects a verifier with leading zero bytes before writing any file.
    for _ in 0..4 {
        match PairingStore::load_or_create(path) {
            Err(HapError::InvalidPairingRecord(message))
                if message == "SRP verifier must contain exactly 384 bytes" => {}
            result => return result,
        }
    }
    PairingStore::load_or_create(path)
}

async fn start_probe_server(store: PairingStore) -> Result<HapServerHandle, HapError> {
    let record = HapServiceRecord::bridge("HomeFerry probe", 0, store.accessory_id()?);
    start_server(
        HapServerConfig {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
            ..Default::default()
        },
        HapBridge::new(record),
        Arc::new(store),
        Arc::new(NullAdvertiser),
    )
    .await
}

#[test]
fn redb_mapping_preserves_switch_ids_in_a_rebuilt_hap_response() -> Result<(), Box<dyn Error>> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("identity.redb");
    let ids = (2, 100, 101);
    let original = graph("Desk switch", false, ids)?;
    {
        let db = Database::create(&path)?;
        let write = db.begin_write()?;
        write.open_table(IDS)?.insert(DEVICE_KEY, ids)?;
        write.commit()?;
    }

    let db = Database::open(&path)?;
    let read = db.begin_read()?;
    let table = read.open_table(IDS)?;
    let stored = table.get(DEVICE_KEY)?.expect("saved mapping").value();
    let rebuilt = graph("Renamed switch", true, stored)?;
    for accessory in [&original, &rebuilt] {
        let service = &accessory.services[0];
        let on = &service.characteristics[0];
        assert_eq!((accessory.aid, service.iid, on.iid), ids);
        assert_eq!(service.service_type, ServiceType::Switch);
        assert_eq!(on.char_type, CharacteristicType::On);
    }
    assert_eq!(
        original.services[0].characteristics[0].value,
        Some(CharValue::Bool(false))
    );
    assert_eq!(
        rebuilt.services[0].characteristics[0].value,
        Some(CharValue::Bool(true))
    );
    assert_ne!(
        rebuilt.services[0].characteristics[1].value,
        original.services[0].characteristics[1].value
    );
    Ok(())
}

fn graph(
    name: &str,
    on: bool,
    ids: (u64, u64, u64),
) -> Result<hap_model::Accessory, Box<dyn Error>> {
    let (aid, service, power) = ids;
    let wire = json!({"accessories": [{"aid": aid, "services": [{
        "iid": service, "type": "49", "characteristics": [
            {"iid": power, "type": "25", "format": "bool", "perms": ["pr", "pw", "ev"], "value": on},
            {"iid": 102, "type": "23", "format": "string", "perms": ["pr"], "value": name}
        ]
    }]}]});
    Ok(parse_accessories(&serde_json::to_vec(&wire)?)?.remove(0))
}
