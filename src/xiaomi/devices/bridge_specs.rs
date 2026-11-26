use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex},
    time::Duration,
};

use tokio::{
    sync::Semaphore,
    task::JoinSet,
    time::{Instant, timeout, timeout_at},
};
use url::Url;

use crate::miot::{self, Profile};

const MAX_PROFILES: usize = 128;
type Resolution = Result<Arc<Profile>, ()>;
type Cache = BTreeMap<(Url, String), (Instant, Resolution)>;

pub(in crate::xiaomi) struct BridgeSpecs {
    endpoint: Mutex<Url>,
    profiles: Mutex<Cache>,
    requests: Semaphore,
}

impl BridgeSpecs {
    pub(in crate::xiaomi) fn new(endpoint: Url) -> Self {
        Self {
            endpoint: Mutex::new(endpoint),
            profiles: Mutex::default(),
            requests: Semaphore::new(8),
        }
    }

    pub(super) fn set_endpoint(&self, endpoint: Url) {
        *self.endpoint.lock().expect("bridge specification endpoint") = endpoint;
    }

    pub(super) async fn resolve_many(
        self: &Arc<Self>,
        client: &reqwest::Client,
        urns: BTreeSet<&str>,
    ) -> BTreeMap<String, Arc<Profile>> {
        let mut tasks = JoinSet::new();
        let mut resolved = BTreeMap::new();
        let deadline = Instant::now() + Duration::from_secs(7);
        for urn in urns {
            let urn = urn.to_owned();
            let client = client.clone();
            let specs = self.clone();
            tasks.spawn(async move {
                let result = specs.resolve(&client, &urn).await;
                (urn, result)
            });
        }
        while let Ok(Some(result)) = timeout_at(deadline, tasks.join_next()).await {
            if let Ok((urn, Ok(profile))) = result {
                resolved.insert(urn, profile);
            }
        }
        resolved
    }

    fn cached(&self, key: &(Url, String)) -> Option<Resolution> {
        self.profiles
            .lock()
            .expect("bridge specification cache")
            .get(key)
            .filter(|(expires, _)| *expires > Instant::now())
            .map(|(_, profile)| profile.clone())
    }

    pub(super) async fn resolve(&self, client: &reqwest::Client, urn: &str) -> Resolution {
        let endpoint = self
            .endpoint
            .lock()
            .expect("bridge specification endpoint")
            .clone();
        let key = (endpoint, urn.to_owned());
        if let Some(result) = self.cached(&key) {
            return result;
        }
        let _slot = self.requests.acquire().await.map_err(|_| ())?;
        if let Some(result) = self.cached(&key) {
            return result;
        }
        let result = timeout(Duration::from_secs(3), miot::spec(client, &key.0, urn))
            .await
            .map_err(|_| ())
            .flatten()
            .map(Arc::new);
        let age = Duration::from_secs(if result.is_ok() { 86400 } else { 60 });
        let mut profiles = self.profiles.lock().expect("bridge specification cache");
        if profiles.len() >= MAX_PROFILES
            && !profiles.contains_key(&key)
            && let Some(old) = profiles
                .iter()
                .min_by_key(|(_, (expires, _))| *expires)
                .map(|(key, _)| key.clone())
        {
            profiles.remove(&old);
        }
        // A successfully resolved revision remains useful during an endpoint outage.
        let result =
            result.or_else(|()| profiles.get(&key).map_or(Err(()), |(_, old)| old.clone()));
        profiles.insert(key, (Instant::now() + age, result.clone()));
        result
    }
}
