//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Proxy: Cocoon proxy
//!
//! ## Contract
//!
//! - `ProxyCocoon(&Arc<ApplicationRunTime>, Target::Enum, &str, Value, u64) ->
//!   Result<Value, String>`: builds `"<target prefix>$<method suffix>"` and
//!   sends it to `cocoon-main` through the IPC provider with `timeout_ms`.
//! - Refuses a sidecar error by returning `Err(String)` (mechanism: `Result`
//!   mapped through `Text`).
//!
//! ## Limits
//!
//! - Does not retry or fall back; the caller chooses how to handle `Err`.
//! - Does not validate `params` or the timeout.
//!
//! Cohesive mechanism: this single helper owns the Cocoon proxy request path.

/// Sends a request to `cocoon-main` for `Target` and `method_suffix` and
/// awaits the reply within `timeout_ms`.
///
/// # Errors
///
/// Returns the sidecar error as a string when the request fails.
pub async fn ProxyCocoon(
	run_time: &Arc<ApplicationRunTime>,

	Target: Target::Enum,

	method_suffix: &str,

	params: Value,

	timeout_ms: u64,
) -> Result<Value, String> {
	let ipc: Arc<dyn IPC::Provider::IPCProviderTrait> =
		run_time.Environment.Require();

	let method = format!("{}${}", Target.GetTargetPrefix(), method_suffix);

	M!(ipc.SendRequestToSideCar(
		"cocoon-main".to_string(),

		method,

		params,

		timeout_ms,
	)
	.await
	|> Text)
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _},
};
use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
