use crate::api::types::{ReportReason, ReportReceipt};
use rusqlite::{params, Connection, Result};

fn connect() -> Result<Connection> {
    Connection::open(std::env::var_os("REPORT_DATABASE").unwrap_or_else(|| "reports.sqlite".into()))
}

pub fn initialize() -> Result<()> {
    connect()?.execute_batch(
        "CREATE TABLE IF NOT EXISTS reports (
        report_id TEXT PRIMARY KEY NOT NULL,
        reporter_id TEXT NOT NULL,
        target_id TEXT NOT NULL,
        reason TEXT NOT NULL
    )",
    )
}

pub(crate) fn save(receipt: &ReportReceipt) -> Result<()> {
    let reason = match receipt.reason {
        ReportReason::Spam => "SPAM",
        ReportReason::Harassment => "HARASSMENT",
        ReportReason::Other => "OTHER",
    };
    connect()?.execute(
        "INSERT INTO reports (report_id, reporter_id, target_id, reason) VALUES (?1, ?2, ?3, ?4)",
        params![
            receipt.report_id,
            receipt.reporter_id,
            receipt.target_id,
            reason
        ],
    )?;
    Ok(())
}
