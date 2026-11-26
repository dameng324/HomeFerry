use std::{sync::Arc, time::Duration};

use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::json;
use tokio::{sync::watch, task::JoinHandle, time::Instant};
use tracing::Instrument;

use super::{
    COOKIE, Credentials, Inner, Reauthorization, complete, equal, nonce, permit, save,
    save_account, set_cookie,
};
use crate::{
    mi_account::{self, Challenge, Region},
    private,
};

const DASHBOARD_WAIT: Duration = Duration::from_secs(8);

type PollResult = Result<Option<mi_account::Session>, mi_account::Error>;

struct UpstreamPoll {
    result: watch::Receiver<Option<PollResult>>,
    task: JoinHandle<()>,
}

impl UpstreamPoll {
    fn start(inner: &Inner, challenge: Arc<Challenge>, remaining: Duration) -> Self {
        let (sender, result) = watch::channel(None);
        let api = inner.qr_api.clone();
        let client = inner.client.clone();
        let task = tokio::spawn(
            async move {
                let reply = api.poll(&client, &challenge, remaining).await;
                let _ = sender.send(Some(reply));
            }
            .in_current_span(),
        );
        Self { result, task }
    }
}

impl Drop for UpstreamPoll {
    fn drop(&mut self) {
        self.task.abort();
    }
}

pub(super) struct Pending {
    browser: zeroize::Zeroizing<String>,
    deadline: Instant,
    challenge: Arc<Challenge>,
    poll: Option<UpstreamPoll>,
}
impl Pending {
    fn active(&self) -> bool {
        self.deadline > Instant::now()
    }

    pub(super) fn visible_to(&self, headers: &HeaderMap) -> bool {
        self.active() && bound(self, headers)
    }
}

pub(super) fn router() -> Router<Arc<Inner>> {
    Router::new()
        .route("/api/miot/auth/qr/start", post(start))
        .route("/api/miot/auth/qr/image", get(image))
        .route("/api/miot/auth/qr/poll", post(poll))
}

#[derive(Deserialize)]
struct Start {
    region: Region,
}

async fn start(
    State(inner): State<Arc<Inner>>,
    headers: HeaderMap,
    Json(input): Json<Start>,
) -> Result<Response, StatusCode> {
    let _operation = permit(&inner)?;
    let api = &inner.qr_api;
    {
        let account = inner.account.lock().await;
        if account.credentials.is_some()
            || account
                .qr
                .as_ref()
                .is_some_and(|pending| pending.active() && !bound(pending, &headers))
        {
            return Err(StatusCode::CONFLICT);
        }
    }
    let challenge = api
        .start(&inner.client, input.region)
        .await
        .map_err(|error| failure("start", error))?;
    let browser = zeroize::Zeroizing::new(nonce()?);
    let ttl = challenge.lifetime;
    let mut response = Json(json!({"expires_in": ttl.as_secs()})).into_response();
    set_cookie(&mut response, &browser, ttl.as_secs())?;
    inner.account.lock().await.qr = Some(Pending {
        browser,
        deadline: Instant::now() + ttl,
        challenge: Arc::new(challenge),
        poll: None,
    });
    tracing::info!(region = input.region.code(), "Xiaomi QR challenge issued");
    Ok(response)
}

async fn image(
    State(inner): State<Arc<Inner>>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    let account = inner.account.lock().await;
    let pending = account
        .qr
        .as_ref()
        .filter(|pending| pending.visible_to(&headers))
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        pending.challenge.png.clone(),
    )
        .into_response())
}

async fn poll(State(inner): State<Arc<Inner>>, headers: HeaderMap) -> Result<Response, StatusCode> {
    let operation = permit(&inner)?;
    let mut result = {
        let mut account = inner.account.lock().await;
        let pending = account
            .qr
            .as_mut()
            .filter(|pending| pending.visible_to(&headers))
            .ok_or(StatusCode::GONE)?;
        let remaining = pending.deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(StatusCode::GONE);
        }
        pending
            .poll
            .get_or_insert_with(|| {
                UpstreamPoll::start(&inner, Arc::clone(&pending.challenge), remaining)
            })
            .result
            .clone()
    };
    let finished = tokio::time::timeout(DASHBOARD_WAIT, result.wait_for(Option::is_some))
        .await
        .map(|result| result.ok().and_then(|reply| reply.clone()));
    let reply = match finished {
        Ok(Some(reply)) => reply,
        Ok(None) => {
            finish_poll(&inner, false).await;
            return Err(StatusCode::BAD_GATEWAY);
        }
        Err(_) => return Ok(Json(json!({"status":"authorizing"})).into_response()),
    };
    let accepted = complete(operation, async move {
        match reply {
            Ok(Some(session)) => {
                let previous = inner.account.lock().await.reauthorization.clone();
                let link = match previous {
                    Some(previous) if previous.scope == Reauthorization::scope(&session) => {
                        previous.link
                    }
                    Some(_) => {
                        finish_poll(&inner, true).await;
                        return Err(StatusCode::UNPROCESSABLE_ENTITY);
                    }
                    None => private::random().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
                };
                save(&inner, Some(credentials(session, link))).await?;
                inner.account.lock().await.qr = None;
                tracing::info!("Xiaomi QR-confirmed session saved");
                Ok(true)
            }
            Ok(None) => {
                finish_poll(&inner, false).await;
                Ok(false)
            }
            Err(error) => {
                finish_poll(
                    &inner,
                    matches!(
                        error,
                        mi_account::Error::Denied
                            | mi_account::Error::VerificationRequired
                            | mi_account::Error::InvalidResponse
                            | mi_account::Error::RateLimited
                    ),
                )
                .await;
                Err(failure("poll", error))
            }
        }
    })
    .await?;
    let mut response =
        Json(json!({"status":if accepted { "authorized" } else { "authorizing" }})).into_response();
    if accepted {
        set_cookie(&mut response, "", 0)?;
    }
    Ok(response)
}

async fn finish_poll(inner: &Inner, clear_challenge: bool) {
    let mut account = inner.account.lock().await;
    if clear_challenge {
        account.qr = None;
    } else if let Some(pending) = &mut account.qr {
        pending.poll = None;
    }
}

pub(super) async fn renew(inner: &Inner) -> Result<(), StatusCode> {
    let api = &inner.qr_api;
    let (current, link) = {
        let account = inner.account.lock().await;
        let credentials = account
            .credentials
            .as_ref()
            .ok_or(StatusCode::UNAUTHORIZED)?;
        (credentials.session.clone(), credentials.link)
    };
    let previous = Reauthorization {
        scope: Reauthorization::scope(&current),
        link,
    };
    match api.renew(&inner.client, current).await {
        Ok(session) => {
            save(inner, Some(credentials(session, link))).await?;
            tracing::info!("Xiaomi service session renewed");
            Ok(())
        }
        Err(error @ (mi_account::Error::Denied | mi_account::Error::VerificationRequired)) => {
            let status = failure("renew", error);
            save_account(inner, None, Some(previous)).await?;
            Err(if status == StatusCode::FORBIDDEN {
                StatusCode::UNAUTHORIZED
            } else {
                status
            })
        }
        Err(error) => Err(failure("renew", error)),
    }
}

fn credentials(session: mi_account::Session, link: [u8; 16]) -> Credentials {
    Credentials { link, session }
}

fn bound(pending: &Pending, headers: &HeaderMap) -> bool {
    headers
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|line| {
            line.split(';')
                .filter_map(|part| part.trim().split_once('='))
                .any(|(name, value)| name == COOKIE && equal(&pending.browser, value))
        })
}

fn failure(stage: &'static str, error: mi_account::Error) -> StatusCode {
    tracing::warn!(stage, reason=?error, "Xiaomi account service rejected or failed");
    match error {
        mi_account::Error::Denied => StatusCode::UNAUTHORIZED,
        mi_account::Error::VerificationRequired => StatusCode::FORBIDDEN,
        mi_account::Error::RateLimited => StatusCode::TOO_MANY_REQUESTS,
        _ => StatusCode::BAD_GATEWAY,
    }
}
