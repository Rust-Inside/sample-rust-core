pub mod types;
use types::{Me, ReportReason, ReportReceipt, RpcContext};

#[rust_inside::server]
pub fn get_me(context: RpcContext) -> Me {
    profile(context.principal, "Martin")
}

fn profile(handle: String, nickname: &str) -> Me {
    let display_name = match nickname.trim() {
        "" => format!("@{handle}"),
        name => name.to_owned(),
    };
    Me {
        id: "u42".into(),
        handle,
        display_name,
    }
}

#[rust_inside::server]
pub fn report(
    context: RpcContext,
    target_id: String,
    reason: ReportReason,
) -> Result<ReportReceipt, String> {
    let receipt = ReportReceipt {
        report_id: context.request_id,
        reporter_id: context.principal,
        target_id,
        reason,
    };
    crate::storage::save(&receipt).map_err(|error| error.to_string())?;
    Ok(receipt)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn display_name_uses_a_trimmed_nickname_or_falls_back_to_the_handle() {
        assert_eq!(
            profile("martin".into(), "  Martin  ").display_name,
            "Martin"
        );
        assert_eq!(profile("martin".into(), "  ").display_name, "@martin");
    }
}
