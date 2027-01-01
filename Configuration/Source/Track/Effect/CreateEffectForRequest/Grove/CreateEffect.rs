//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Grove::CreateEffect: Grove effect constructor
//!
//! ## Contract
//!
//! - `Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for a `grove:*` method and returns `None` otherwise.
//! - The effect delegates to
//!   `IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::Route::Fn`
//!   with the method name and the single `Parameters` value as `Arguments[0]`.
//!
//! ## Limits
//!
//! - Parameters arrive as one JSON value; does not validate registration here.

/// Builds the effect for a `grove:*` method, or returns `None` when not
/// matched.
pub fn Fn<R: Runtime>(
	MethodName: &str,

	Parameters: Value,
) -> Option<Result<MappedEffect, String>> {
	if !super::Matches::Fn(MethodName) {
		return None;
	}

	let Method = MethodName.to_string();

	effect!(run_time, {
		crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::Route::Fn(
			&Method,

			&[Parameters],
		)
			.unwrap_or_else(|| {
				Err(format!("Unhandled grove command: {}", Method))
			})
	})
}

use serde_json::Value;
use tauri::Runtime;

use crate::Track::Effect::MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect;
