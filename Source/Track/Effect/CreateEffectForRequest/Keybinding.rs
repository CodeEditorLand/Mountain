/// matches.
pub fn Matches(MethodName:&str) -> bool {
	match MethodName {
		"Keybinding.GetResolved" => true,

		_ => false,
	}
}

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Keybinding,
	Keybinding::Provider::Trait as _,
};
use serde_json::Value;
use tauri::Runtime;

use crate::Track::Effect::MappedEffectType::MappedEffect;

/// Creates effect.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"Keybinding.GetResolved" => {
			crate::effect!(run_time, {
				let provider:Arc<dyn Keybinding::Provider::Trait> =
					run_time.Environment.Require();

				provider
					.GetResolvedKeybinding()
					.await
					.map_err(|e| e.to_string())
			})
		},

		_ => None,
	}
}
