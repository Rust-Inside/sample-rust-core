use ::sample_rust_core as sdk_core;
use axum::{http::StatusCode, routing::post, Json, Router};
use serde_json::Value;

#[derive(Clone)]
pub struct Principal(pub String);

mod wire {
use super::sdk_core;
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) enum ReportReason {
    #[serde(rename = "SPAM")]
    Spam,
    #[serde(rename = "HARASSMENT")]
    Harassment,
    #[serde(rename = "OTHER")]
    Other,
}

impl From<sdk_core::api::types::ReportReason> for ReportReason {
    fn from(value: sdk_core::api::types::ReportReason) -> Self {
        match value {
            sdk_core::api::types::ReportReason::Spam => Self::Spam,
            sdk_core::api::types::ReportReason::Harassment => Self::Harassment,
            sdk_core::api::types::ReportReason::Other => Self::Other,
        }
    }
}

impl From<ReportReason> for sdk_core::api::types::ReportReason {
    fn from(value: ReportReason) -> Self {
        match value {
            ReportReason::Spam => Self::Spam,
            ReportReason::Harassment => Self::Harassment,
            ReportReason::Other => Self::Other,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Me {
    pub id: String,
    pub handle: String,
    pub display_name: String,
}

impl From<sdk_core::api::types::Me> for Me {
    fn from(value: sdk_core::api::types::Me) -> Self {
        Self {
            id: value.id,
            handle: value.handle,
            display_name: value.display_name,
        }
    }
}

impl From<Me> for sdk_core::api::types::Me {
    fn from(value: Me) -> Self {
        Self {
            id: value.id,
            handle: value.handle,
            display_name: value.display_name,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ReportReceipt {
    pub report_id: String,
    pub reporter_id: String,
    pub target_id: String,
    pub reason: ReportReason,
}

impl From<sdk_core::api::types::ReportReceipt> for ReportReceipt {
    fn from(value: sdk_core::api::types::ReportReceipt) -> Self {
        Self {
            report_id: value.report_id,
            reporter_id: value.reporter_id,
            target_id: value.target_id,
            reason: value.reason.into(),
        }
    }
}

impl From<ReportReceipt> for sdk_core::api::types::ReportReceipt {
    fn from(value: ReportReceipt) -> Self {
        Self {
            report_id: value.report_id,
            reporter_id: value.reporter_id,
            target_id: value.target_id,
            reason: value.reason.into(),
        }
    }
}
}

async fn call_0(
    principal: Option<axum::Extension<Principal>>,
    body: axum::body::Bytes,
) -> Result<Json<wire::Me>, StatusCode> {
    let principal = principal.ok_or(StatusCode::UNAUTHORIZED)?.0;
    let context = sdk_core::api::types::RpcContext {
        principal: principal.0,
        request_id: uuid::Uuid::new_v4().to_string(),
    };
    if !body.is_empty() {
        let fields: serde_json::Map<String, Value> = serde_json::from_slice(&body).map_err(|_| StatusCode::BAD_REQUEST)?;
        if !fields.is_empty() { return Err(StatusCode::BAD_REQUEST); }
    }
    let result = tokio::task::spawn_blocking(move || sdk_core::api::get_me(context))
        .await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(result.into()))
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Args1 {
    target_id: String,
    reason: wire::ReportReason,
}

async fn call_1(
    principal: Option<axum::Extension<Principal>>,
    body: Result<Json<serde_json::Map<String, Value>>, axum::extract::rejection::JsonRejection>,
) -> Result<Json<wire::ReportReceipt>, StatusCode> {
    let principal = principal.ok_or(StatusCode::UNAUTHORIZED)?.0;
    let context = sdk_core::api::types::RpcContext {
        principal: principal.0,
        request_id: uuid::Uuid::new_v4().to_string(),
    };
    let Json(body) = body.map_err(|_| StatusCode::BAD_REQUEST)?;
    let args: Args1 = serde_json::from_value(Value::Object(body)).map_err(|_| StatusCode::BAD_REQUEST)?;
    let result = tokio::task::spawn_blocking(move || sdk_core::api::report(context, args.target_id, args.reason.into()))
        .await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(result.into()))
}

pub fn router() -> Router {
    Router::new()
        .route("/rpc/getMe", post(call_0))
        .route("/rpc/report", post(call_1))
}
