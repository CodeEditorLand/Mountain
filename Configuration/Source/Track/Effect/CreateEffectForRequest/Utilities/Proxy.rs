//! # Mountain::Track::Effect::CreateEffectForRequest::Utilities::Proxy
//!
//! ## What this is
//!
//! Cocoon-proxy helper for `CreateEffectForRequest` handlers: collapses the
//! repeated `Require()` / `format!` / `SendRequestToSideCar` boilerplate for
//! the 17 proxy handlers into `proxy_cocoon`, building `"<prefix>$<suffix>"`
//! against `cocoon-main`.
//!
//! ## What it refuses
//!
//! - Sidecar errors: converted to strings for the caller's fallback choice.

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _},
};
use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

/// proxy cocoon.
pub async fn proxy_cocoon(
	run_time:&Arc<ApplicationRunTime>,

	target:Target::Enum,

	method_suffix:&str,

	params:Value,

	timeout_ms:u64,
) -> Result<Value, String> {
	let ipc:Arc<dyn IPC::Provider::Trait> = run_time.Environment.Require();

	let method = format!("{}${}", target.GetTargetPrefix(), method_suffix);

	M!(ipc.SendRequestToSideCar(
		"cocoon-main".to_string(),

		method,

		params,

		timeout_ms,
	)
	.await
	|> Text)
}
