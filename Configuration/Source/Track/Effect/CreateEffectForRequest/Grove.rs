//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Grove: Grove registry effects
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for every `grove:*` method.
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for a `grove:*` method and returns `None`
//!   otherwise.
//! - The effect delegates to `IPC::WindServiceHandlers::Grove::Route` with the
//!   method name and the single `Parameters` value as `Arguments[0]`, resolving
//!   to the `ServiceRegistrationResult` / `ServiceRegistration` JSON; an
//!   unknown `grove:*` command resolves to `Err("Unhandled grove command:
//!   <name>")`.
//! - `MUST` keep this domain arm reachable from the gRPC/Spine path
//!   (`process_cocoon_request` → `DispatchSideCarRequest` →
//!   `CreateEffectForRequest`), which is how Grove's `ServiceRegister` reaches
//!   Mountain.
//! - Refuses a non-`grove:*` method by returning `None` (mechanism: `Matches`).
//!
//! ## Limits
//!
//! - Parameters arrive as one JSON value (object or JSON string); the Spine
//!   transport that frames `grove:*` requests is Grove's side.
//! - Does not validate the registration here; `Grove::Route` owns validation.

use serde_json::Value;

use tauri::Runtime;

use crate::Track::Effect::MappedEffectType::MappedEffect;

/// Returns whether `MethodName` is a `grove:*` service registry method.
pub fn Matches(MethodName:&str) -> bool {

	crate::EffectClaims::Matches("Grove", MethodName)
}

/// Builds the effect for a `grove:*` method, or returns `None` when not
/// matched.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	if !Matches(MethodName) {
		return None;
	}

	let Method = MethodName.to_string();

	effect!(run_time, {
		crate::IPC::WindServiceHandlers::Grove::Route(&Method, &[Parameters])
			.unwrap_or_else(|| {
				Err(format!("Unhandled grove command: {}", Method))
			})
	})
}
