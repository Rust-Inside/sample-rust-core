use crate::api::types::{ReportReason, ReportReceipt};
use axum::http::StatusCode;
pub use report_sample_store::initialize;

pub(crate) fn save(receipt: &ReportReceipt) -> Result<(), StatusCode> {
    let reason = match receipt.reason {
        ReportReason::Spam => "SPAM",
        ReportReason::Harassment => "HARASSMENT",
        ReportReason::Other => "OTHER",
    };
    report_sample_store::save(
        &receipt.report_id,
        &receipt.reporter_id,
        &receipt.target_id,
        reason,
    )
}
