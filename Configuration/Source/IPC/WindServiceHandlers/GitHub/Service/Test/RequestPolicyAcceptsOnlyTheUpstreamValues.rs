//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Test::RequestPolicyAcceptsOnlyTheUpstreamValues: request policy accepts only upstream priority, retry and rate-limit values

#[test]
fn Request_Policy_Accepts_Only_The_Upstream_Values() {
	assert!(
		PolicyValidate::Fn(&json!({ "method": "GET", "path": "/" })).is_ok()
	);

	assert!(
		PolicyValidate::Fn(&json!({
			"options": { "priority": "interactive", "noCache": true },
			"policy": { "retry": false, "rateLimitResource": "agents:sandbox" },
		}))
		.is_ok()
	);

	assert!(
		PolicyValidate::Fn(&json!({ "options": { "priority": "later" } }))
			.expect_err("unknown priority")
			.Kind
			== "validation"
	);

	assert!(
		PolicyValidate::Fn(&json!({ "policy": { "retry": true } }))
			.expect_err("retry true")
			.Kind
			== "validation"
	);

	assert!(
		PolicyValidate::Fn(
			&json!({ "policy": { "rateLimitResource": "other" } })
		)
		.expect_err("unknown resource")
		.Kind
			== "validation"
	);
}

use serde_json::json;

use super::super::Request::PolicyValidate;
