//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Keybinding::CreateEffect: keybinding effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect that reads the resolved keybinding and returns `None`
//!   otherwise.
//! - Refuses any other method by returning `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not read or mutate keybindings; it only returns the provider's
//!   resolved set.

/// Builds the keybinding effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when `GetResolvedKeybinding` fails.
pub fn Fn<R: Runtime>(
	MethodName: &str,

	Parameters: Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"Keybinding.GetResolved" => {
			effect!(run_time, {
				let provider: Arc<dyn Keybinding::WorkbenchKeybinding> =
					run_time.Environment.Require();

				M!(provider
					.GetResolvedKeybinding()
					.await
					|> Text)
			})
		},

		_ => None,
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Keybinding,
	Keybinding::WorkbenchKeybinding as _,
};
use serde_json::Value;
use tauri::Runtime;

use crate::Track::Effect::MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect;
