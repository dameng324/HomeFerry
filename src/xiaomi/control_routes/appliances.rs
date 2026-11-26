use std::{collections::BTreeMap, sync::Arc};

use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{DashboardProfile, Scope, Target, check_snapshot, cloud_status, snapshot};
use crate::{
    miot::{
        Property,
        appliance::{Appliance, CommandTarget, Field},
    },
    xiaomi::{Inner, access, complete, permit},
};

#[derive(Serialize)]
pub(super) struct ApplianceView {
    fields: BTreeMap<String, FieldView>,
    commands: BTreeMap<String, String>,
}

#[derive(Serialize)]
struct FieldView {
    #[serde(flatten)]
    spec: Field,
    value: Option<Value>,
}

impl ApplianceView {
    pub(super) fn read<'a>(
        profile: &Appliance,
        lookup: impl Fn(&Property) -> Option<&'a Value>,
    ) -> Self {
        Self {
            fields: profile
                .fields
                .iter()
                .map(|(id, field)| {
                    let value = lookup(&field.key).and_then(|value| field.observe(value));
                    (
                        id.clone(),
                        FieldView {
                            spec: field.clone(),
                            value,
                        },
                    )
                })
                .collect(),
            commands: profile
                .commands
                .iter()
                .map(|(id, command)| (id.clone(), command.label.clone()))
                .collect(),
        }
    }
}

#[derive(Deserialize)]
pub(super) struct Request {
    id: String,
    #[serde(flatten)]
    operation: Operation,
}

#[derive(Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case")]
enum Operation {
    Set { field: String, value: Value },
    Command { command: String },
}

pub(super) async fn write(
    State(inner): State<Arc<Inner>>,
    Json(request): Json<Request>,
) -> Result<StatusCode, StatusCode> {
    let snapshot = snapshot(&inner).await?;
    let target = Target::find(&snapshot, &request.id, Scope(None), true)?;
    let DashboardProfile::Appliance(profile, _) =
        inner.controls.resolve(&inner.client, target.urn).await?
    else {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    };
    let unsupported = StatusCode::UNPROCESSABLE_ENTITY;
    let command = match request.operation {
        Operation::Set { field, value } => {
            let field = profile.fields.get(&field).ok_or(unsupported)?;
            CommandTarget::Property(field.key.clone(), field.encode(&value).ok_or(unsupported)?)
        }
        Operation::Command { command } => profile
            .commands
            .get(&command)
            .ok_or(unsupported)?
            .target
            .clone(),
    };
    let did = target.provider.to_owned();
    let operation = permit(&inner)?;
    complete(operation, async move {
        check_snapshot(&inner, &snapshot).await?;
        let session = access(&inner).await?;
        match command {
            CommandTarget::Property(mut key, value) => {
                key.did = did;
                inner
                    .cloud
                    .write(&inner.client, &session, &key, &value)
                    .await
            }
            CommandTarget::Action { siid, aiid } => {
                inner
                    .cloud
                    .action(&inner.client, &session, &did, siid, aiid)
                    .await
            }
        }
        .map_err(cloud_status)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
