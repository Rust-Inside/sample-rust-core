pub struct RpcContext {
    pub principal: String,
    pub request_id: String,
}

pub enum ReportReason {
    Spam,
    Harassment,
    Other,
}

pub struct ReportReceipt {
    pub report_id: String,
    pub reporter_id: String,
    pub target_id: String,
    pub reason: ReportReason,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Me {
    pub id: String,
    pub handle: String,
    pub display_name: String,
}
