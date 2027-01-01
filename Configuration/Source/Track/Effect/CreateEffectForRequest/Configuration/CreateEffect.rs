//! # CreateEffectForRequest::Configuration::CreateEffect: configuration effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for each configuration method `Matches::Fn` claims, or
//!   returns `None` for a method this module does not handle.
//! - Every successful update is persisted by the provider, which is the single
//!   notifier for `sky://configuration/changed` and Cocoon
//!   `configuration.changed`; this effect does not emit a second copy.
//!
//! ## Limits
//!
//! - Does not roll back or report provider notification failures.
//! - Does not derive a target when the extHost sends `null` (omitted target).

/// Builds the configuration effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// The effect resolves to `Err(String)` when inspection or update fails; emit
/// and notification failures are logged and ignored.
pub fn Fn<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"config.get" => {
			effect!(run_time, {
				let (Key, Overrides) = InspectRequestOf(&Parameters);

				InspectValue(&run_time, Key, Overrides).await
			})
		},

		"config.update" => {
			effect!(run_time, {
				let Request = LegacyRequestOf(&Parameters);

				UpdateConfigurationValueAndNotify(
					run_time,

					Request,

					"config.update",
				)
				.await
			})
		},

		"Configuration.Inspect" => {
			effect!(run_time, {
				let (Key, Overrides) = InspectRequestOf(&Parameters);

				InspectValue(&run_time, Key, Overrides).await
			})
		},

		// Relay's canonical wire name for MainThreadConfigurationShape's
		// `$updateConfigurationOption` / `$removeConfigurationOption`, and the
		// legacy `[key, value, target]` Sky/Wind shape.
		"Configuration.Update" => {
			effect!(run_time, {
				let Request = ConfigurationUpdateRequestOf(&Parameters);

				UpdateConfigurationValueAndNotify(
					run_time,

					Request,

					"Configuration.Update",
				)
				.await
			})
		},

		// MainThreadConfigurationShape.$updateConfigurationOption: positional
		// `[target, key, value, overrides, scopeToLanguage]` using the extHost
		// internal ConfigurationTarget numbering (2=User, 5=Workspace,
		// 6=WorkspaceFolder, 8=Memory).
		"updateConfigurationOption" | "$updateConfigurationOption" => {
			effect!(run_time, {
				let Request = MainThreadRequestOf(&Parameters, false);

				UpdateConfigurationValueAndNotify(
					run_time,

					Request,

					"updateConfigurationOption",
				)
				.await
			})
		},

		// MainThreadConfigurationShape.$removeConfigurationOption: a null
		// value removes the key in the provider.
		"removeConfigurationOption" | "$removeConfigurationOption" => {
			effect!(run_time, {
				let Request = MainThreadRequestOf(&Parameters, true);

				UpdateConfigurationValueAndNotify(
					run_time,

					Request,

					"removeConfigurationOption",
				)
				.await
			})
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn InspectRequestOf_Reads_Key_And_Overrides() {
		let (Key, Overrides) = InspectRequestOf(&json!({
			"key": "editor.tabSize",
			"overrides": { "overrideIdentifier": "typescript" },
		}));

		assert_eq!(Key, "editor.tabSize");

		assert_eq!(Overrides.OverrideIdentifier.as_deref(), Some("typescript"));

		let (Key, Overrides) = InspectRequestOf(
			&json!(["editor.tabSize", { "overrideIdentifier": "json" }]),
		);

		assert_eq!(Key, "editor.tabSize");

		assert_eq!(Overrides.OverrideIdentifier.as_deref(), Some("json"));

		let (Key, Overrides) = InspectRequestOf(&json!(["editor.tabSize"]));

		assert_eq!(Key, "editor.tabSize");

		assert!(Overrides.OverrideIdentifier.is_none());
	}

	#[test]
	fn ConfigurationUpdateRequestOf_Detects_Update_And_Remove_Shapes() {
		// Five positional args: update with value and overrides.
		let Update = ConfigurationUpdateRequestOf(&json!([
			5,

			"editor.tabSize",

			4,

			{ "overrideIdentifier": "typescript" },

			true
		]));

		assert_eq!(Update.Key, "editor.tabSize");

		assert_eq!(Update.Value, json!(4));

		assert_eq!(Update.Target, Target::Enum::Workspace);

		assert_eq!(Update.ScopeToLanguage, Some(true));

		// Four positional args ending in a boolean: remove.
		let Remove = ConfigurationUpdateRequestOf(&json!([
			5,

			"editor.tabSize",

			{},

			false
		]));

		assert!(Remove.Value.is_null());

		// Three positional args ending in an overrides-only object: remove.
		let Remove = ConfigurationUpdateRequestOf(&json!([
			6,

			"editor.tabSize",

			{ "resource": { "path": "/a.ts", "scheme": "file" } }
		]));

		assert!(Remove.Value.is_null());

		// Three positional args ending in a scalar: update.
		let Update =
			ConfigurationUpdateRequestOf(&json!([2, "editor.tabSize", 8]));

		assert_eq!(Update.Value, json!(8));

		// Two positional args: remove.
		let Remove =
			ConfigurationUpdateRequestOf(&json!([2, "editor.tabSize"]));

		assert!(Remove.Value.is_null());
	}

	use serde_json::json;

	use Common::Configuration::DTO::Target;

	use super::*;
}

use serde_json::Value;

use tauri::Runtime;

use crate::Track::Effect::MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect;

use super::{
	Operation::{
		InspectValue::Fn as InspectValue,
		UpdateConfigurationValueAndNotify::Fn as UpdateConfigurationValueAndNotify,
	},
	Request::{
		ConfigurationUpdateRequestOf::Fn as ConfigurationUpdateRequestOf,
		InspectRequestOf::Fn as InspectRequestOf,
		LegacyRequestOf::Fn as LegacyRequestOf,
		MainThreadRequestOf::Fn as MainThreadRequestOf,
	},
};
