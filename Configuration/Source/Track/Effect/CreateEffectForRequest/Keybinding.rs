//! # CreateEffectForRequest::Keybinding: the keybinding method
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true only for `Keybinding.GetResolved`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect that reads the resolved keybinding.
//! - Refuses any other method with `Matches == false` and `CreateEffect ==
//!   None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not read or mutate keybindings; it only returns the provider's
//!   resolved set.

/// Returns `true` when `MethodName` is `Keybinding.GetResolved`.
pub fn Matches(MethodName:&str) -> bool {

	match MethodName {
		"Keybinding.GetResolved" => true,

		_ => false,
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Keybinding,
	Keybinding::Trait as _,
};

use serde_json::Value;

use tauri::Runtime;

use crate::Track::Effect::MappedEffectType::MappedEffect;

/// Builds the keybinding effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when `GetResolvedKeybinding` fails.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"Keybinding.GetResolved" => {
			effect!(run_time, {
				let provider:Arc<dyn Keybinding::Trait> =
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
