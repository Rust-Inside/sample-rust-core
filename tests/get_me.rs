use sample_rust_core::api::{get_me, types::RpcContext};
use serde_json::json;

#[test]
fn the_legacy_profile_keeps_its_wire_fields() {
    let context = RpcContext {
        principal: "martin".into(),
        request_id: "test".into(),
    };
    let profile = serde_json::to_value(get_me(context)).unwrap();
    assert_eq!(
        profile,
        json!({"id":"u42","handle":"martin","displayName":"Martin"})
    );
}
