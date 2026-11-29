use std::{collections::BTreeMap, fmt::Write, sync::Arc, time::Duration};

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use serde_json::{Value, json};
use tokio::time::Instant;

use super::{Inner, complete, permit, rotate, unix_now};
use crate::inventory;

const BASE: &str = "/api/miot/inventory";
pub(super) const VIEW: &str = "/api/miot/inventory/view";
const REFRESH: &str = "/api/miot/inventory/refresh";
const FRESH_FOR: u64 = 900;
const SYNC_DEADLINE: Duration = Duration::from_secs(25);

#[derive(Default)]
pub(super) struct Cache {
    snapshot: Option<Arc<inventory::Snapshot>>,
    refreshing: bool,
    last_error: Option<&'static str>,
}

impl Cache {
    pub(super) fn snapshot(&self) -> Option<Arc<inventory::Snapshot>> {
        self.snapshot.clone()
    }
}

struct View {
    status: &'static str,
    refreshing: bool,
    last_error: Option<&'static str>,
    snapshot: Option<Arc<inventory::Snapshot>>,
}

pub(super) fn router() -> Router<Arc<Inner>> {
    Router::new()
        .route(BASE, get(json_view))
        .route(REFRESH, post(refresh))
        .route(VIEW, get(page).post(page_refresh))
}

async fn data(inner: &Inner) -> View {
    let account = inner.account.lock().await;
    let cache = &account.inventory;
    let status = match &cache.snapshot {
        _ if account.credentials.is_none() => "disconnected",
        None => "empty",
        Some(snapshot)
            if cache.last_error.is_some()
                || unix_now().saturating_sub(snapshot.fetched_at) >= FRESH_FOR =>
        {
            "stale"
        }
        Some(_) => "ready",
    };
    View {
        status,
        refreshing: cache.refreshing,
        last_error: cache.last_error,
        snapshot: cache.snapshot.clone(),
    }
}

async fn json_view(State(inner): State<Arc<Inner>>) -> Json<Value> {
    let view = data(&inner).await;
    Json(
        json!({"status":view.status, "refreshing":view.refreshing, "last_error":view.last_error, "snapshot":view.snapshot.as_deref()}),
    )
}

pub(super) async fn snapshot(inner: &Inner) -> Option<Arc<inventory::Snapshot>> {
    inner.account.lock().await.inventory.snapshot.clone()
}

async fn page(State(inner): State<Arc<Inner>>) -> Html<String> {
    Html(render(&data(&inner).await, &inner).await)
}

async fn page_refresh(State(inner): State<Arc<Inner>>) -> Response {
    match synchronize(inner.clone()).await {
        Ok(()) => Redirect::to(VIEW).into_response(),
        Err(status) => {
            let mut page = render(&data(&inner).await, &inner).await;
            let _ = write!(
                page,
                "<p>Refresh request returned HTTP {}.</p>",
                status.as_u16()
            );
            (status, Html(page)).into_response()
        }
    }
}

async fn refresh(State(inner): State<Arc<Inner>>) -> Result<StatusCode, StatusCode> {
    synchronize(inner).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn synchronize(inner: Arc<Inner>) -> Result<(), StatusCode> {
    let operation = permit(&inner)?;
    complete(operation, async move {
        {
            let mut account = inner.account.lock().await;
            if account.credentials.is_none() {
                return Err(StatusCode::UNAUTHORIZED);
            }
            account.inventory.refreshing = true;
        }
        let result = fetch(&inner).await;
        let mut account = inner.account.lock().await;
        account.inventory.refreshing = false;
        match result {
            Ok(snapshot) => {
                tracing::info!(
                    homes = snapshot.homes.len(),
                    devices = snapshot.devices.len(),
                    "Xiaomi inventory refreshed"
                );
                account.inventory.snapshot = Some(Arc::new(snapshot));
                account.inventory.last_error = None;
                Ok(())
            }
            Err((status, error)) => {
                tracing::warn!(
                    status = status.as_u16(),
                    reason = error,
                    "Xiaomi inventory refresh failed"
                );
                account.inventory.last_error = Some(error);
                Err(status)
            }
        }
    })
    .await
}

async fn fetch(inner: &Inner) -> Result<inventory::Snapshot, (StatusCode, &'static str)> {
    let cloud = &inner.cloud;
    let deadline = Instant::now() + SYNC_DEADLINE;
    let result = fetch_until(deadline, inner, cloud).await;
    match result {
        Err(inventory::Error::Unauthorized) if Instant::now() < deadline => {
            rotate(inner).await.map_err(renewal_error)?;
            fetch_until(deadline, inner, cloud)
                .await
                .map_err(cloud_error)
        }
        result => result.map_err(cloud_error),
    }
}

async fn fetch_until(
    deadline: Instant,
    inner: &Inner,
    cloud: &inventory::Cloud,
) -> Result<inventory::Snapshot, inventory::Error> {
    let access = super::access(inner)
        .await
        .map_err(|_| inventory::Error::Unauthorized)?;
    tokio::time::timeout_at(deadline, cloud.fetch(&inner.client, &access))
        .await
        .map_err(|_| inventory::Error::Unavailable)?
}

fn renewal_error(status: StatusCode) -> (StatusCode, &'static str) {
    let reason = match status {
        StatusCode::UNAUTHORIZED => "reauthorization_required",
        StatusCode::TOO_MANY_REQUESTS => "rate_limited",
        _ => "token_refresh_failed",
    };
    (status, reason)
}

fn cloud_error(error: inventory::Error) -> (StatusCode, &'static str) {
    match error {
        inventory::Error::Unauthorized => (StatusCode::UNAUTHORIZED, "inventory_unauthorized"),
        inventory::Error::Forbidden => (StatusCode::FORBIDDEN, "inventory_forbidden"),
        inventory::Error::RateLimited(_) => (StatusCode::TOO_MANY_REQUESTS, "rate_limited"),
        inventory::Error::Unavailable => (StatusCode::BAD_GATEWAY, "provider_unavailable"),
        inventory::Error::Incomplete => (StatusCode::BAD_GATEWAY, "incomplete_inventory"),
        inventory::Error::Limit => (StatusCode::BAD_GATEWAY, "inventory_limit"),
    }
}

async fn render(view: &View, inner: &Inner) -> String {
    let mut html = String::from(
        r#"<!doctype html><meta charset="utf-8"><title>HomeFerry Xiaomi inventory</title><h1>Xiaomi inventory</h1><p><a href="/api/miot/auth">Account authorization</a> · <a href="/api/miot/inventory">Inventory JSON</a></p><form method="post" action="/api/miot/inventory/view"><button>Refresh inventory</button></form>"#,
    );
    let _ = write!(
        html,
        "<p>Snapshot: {}{}</p>",
        view.status,
        if view.refreshing { " (refreshing)" } else { "" }
    );
    if let Some(error) = view.last_error {
        let _ = write!(html, "<p>Last refresh error: {error}</p>");
    }
    let Some(snapshot) = &view.snapshot else {
        return html;
    };
    let _ = write!(
        html,
        "<p>Region: {}. Last successful refresh (Unix seconds): {}.</p><h2>Homes and rooms</h2><ul>",
        escape(&snapshot.region),
        snapshot.fetched_at
    );
    let mut homes = BTreeMap::new();
    let mut rooms = BTreeMap::new();
    for home in &snapshot.homes {
        homes.insert(home.id.as_str(), home.name.as_str());
        let _ = write!(
            html,
            "<li>{}{}<ul>",
            escape(&home.name),
            if home.shared { " (shared)" } else { "" }
        );
        for room in &home.rooms {
            let label = room.name.as_deref().unwrap_or(room.id.as_str());
            rooms.insert((home.id.as_str(), room.id.as_str()), label);
            let _ = write!(html, "<li>{}</li>", escape(label));
        }
        html.push_str("</ul></li>");
    }
    html.push_str("</ul><h2>Devices</h2><table><thead><tr><th>Name</th><th>Device ID</th><th>Model</th><th>Online</th><th>Locations</th></tr></thead><tbody>");
    for device in &snapshot.devices {
        let online = match device.online {
            Some(true) => "Yes",
            Some(false) => "No",
            None => "Unknown",
        };
        let _ = write!(
            html,
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{online}</td><td>",
            escape(&device.name),
            escape(&device.id),
            escape(device.model.as_deref().unwrap_or(""))
        );
        if device.locations.is_empty() {
            html.push_str(if device.directly_shared {
                "Directly shared"
            } else {
                "Unassigned"
            });
        }
        for (index, location) in device.locations.iter().enumerate() {
            if index > 0 {
                html.push_str("; ");
            }
            let home = homes
                .get(location.home_id.as_str())
                .copied()
                .unwrap_or(&location.home_id);
            let room = location.room_id.as_deref().map(|id| {
                rooms
                    .get(&(location.home_id.as_str(), id))
                    .copied()
                    .unwrap_or(id)
            });
            let _ = write!(
                html,
                "{} / {}",
                escape(home),
                escape(room.unwrap_or("No room"))
            );
        }
        html.push_str("</td></tr>");
    }
    html.push_str("</tbody></table>");
    super::devices::selection_buttons(&mut html, inner, snapshot).await;
    html
}

pub(super) fn escape(input: &str) -> String {
    let mut result = String::new();
    for ch in input.chars() {
        match ch {
            '&' => result.push_str("&amp;"),
            '<' => result.push_str("&lt;"),
            '>' => result.push_str("&gt;"),
            '"' => result.push_str("&quot;"),
            '\'' => result.push_str("&#39;"),
            _ => result.push(ch),
        }
    }
    result
}

#[cfg(test)]
mod tests;
