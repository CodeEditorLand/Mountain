//! # CreateEffectForRequest::Configuration: the configuration methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for `config.get`, `config.update`,
//!   `Configuration.Inspect`, `Configuration.Update`, the MainThread
//!   configuration methods `updateConfigurationOption` and
//!   `removeConfigurationOption`, and their `$`-prefixed aliases.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those methods.
//! - State machine: `Initialized` (the provider's merged configuration is
//!   ready) -> `ValueUpdated` (`Provider::Trait::UpdateConfigurationValue`
//!   succeeded) -> `ConfigurationChanged` (the provider emits one
//!   `sky://configuration/changed` for Sky and sends Cocoon one
//!   `configuration.changed` carrying the full `IConfigurationInitData`
//!   snapshot plus vanilla `IConfigurationChange { keys, overrides }`). A
//!   failed provider write stays at `Initialized` and emits nothing.
//! - Invariant: every successful update produces one full configuration
//!   snapshot (`defaults`, `userLocal`, `workspace`, per-folder `folders` and
//!   language `overrides`) and one change `{ keys, overrides }`. The effect
//!   itself does not emit or send a second copy; the provider write is the
//!   single notifier, so Sky listeners and `onDidChangeConfiguration` fire
//!   once.
//! - `Configuration.Update` accepts both the MainThreadConfiguration positional
//!   shapes (`[target, key, value, overrides, scopeToLanguage]` for update and
//!   `[target, key, overrides, scopeToLanguage]` for remove) and the legacy
//!   `[key, value, target]` shape. MainThread targets use the extHost internal
//!   `ConfigurationTarget` numbering (`2`=User, `3`=UserLocal, `4`=UserRemote,
//!   `5`=Workspace, `6`=WorkspaceFolder, `8`=Memory); legacy targets use
//!   `0`=User, `1`=Workspace, `2`=WorkspaceFolder.
//! - `updateConfigurationOption` / `$updateConfigurationOption` and
//!   `removeConfigurationOption` / `$removeConfigurationOption` accept the
//!   MainThreadConfiguration positional shape. `removeConfigurationOption`
//!   sends a null value, which the provider treats as key removal.
//! - Language overrides (`overrides.overrideIdentifier`) are forwarded to the
//!   provider and reported in `change.overrides` as `[[identifier, [key]]]`;
//!   `scopeToLanguage: false` drops the language identifier so the write
//!   targets the base key; `scopeToLanguage: true` always writes the language
//!   block; `scopeToLanguage: undefined` (`None`) writes the base key unless
//!   the target already has a language override for the key, in which case the
//!   provider writes the language block.
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//! - `config.get` and `Configuration.Inspect` accept the object shape `{ key |
//!   section, overrides? }` and the positional `[key, overrides?]` shape; the
//!   overrides (`resource`, `overrideIdentifier`) are forwarded to
//!   `InspectConfigurationValue` so folder and language-scoped inspection is
//!   answered for the requested scope instead of always the base scope.
//!
//! ## Limits
//!
//! - Does not roll back or report provider notification failures; only the
//!   provider update error is returned.
//! - Does not add a `workspaceFolder` scope field beyond vanilla
//!   `IConfigurationInitData`'s per-folder `folders` pairs; the provider writes
//!   `WorkspaceFolder` to the open folder containing `overrides.resource`,
//!   falling back to the first open folder when it is absent or unmatched.
//! - Does not fire when the provider rejects the write (`Default`/`Policy`,
//!   missing paths or folders, or serialization failures).
//! - Does not derive a target when the extHost sends `null` (omitted target);
//!   defaults to `Target::Enum::User` instead of vanilla's resource/workspace
//!   derivation.
//! - The `scopeToLanguage: undefined` fallback is resolved by the provider
//!   against the target's existing language override; this effect forwards the
//!   raw `Option<bool>` and does not inspect the target itself.

/// Returns `true` when `MethodName` is one of the configuration methods
/// claimed by `EffectClaims` (`config.get`, `config.update`,
/// `Configuration.Inspect`, `Configuration.Update`, the MainThread
/// `updateConfigurationOption` / `removeConfigurationOption` pair and their
/// `$`-prefixed aliases).
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("Configuration").contains(&MethodName)
}

use std::sync::Arc;

use Common::{
	Configuration,
	Configuration::{
		DTO::{Overrides, Target},
		Inspector::Trait as _,
		Provider::Trait as _,
	},
	Environment::Requires::Trait as _,
};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{StringAt, ValAt},
		MappedEffectType::MappedEffect,
	},
};

/// Maps the extHost internal `ConfigurationTarget` number to Common's target.
fn TargetFromInternal(Value:Option<u64>) -> Target::Enum {
	match Value {
		// `APPLICATION` and `USER` both write to the user settings store.
		Some(1) | Some(2) => Target::Enum::User,

		Some(3) => Target::Enum::UserLocal,

		// Land has no settings-sync backend, so remote user settings share
		// the user store.
		Some(4) => Target::Enum::User,

		Some(5) => Target::Enum::Workspace,

		Some(6) => Target::Enum::WorkspaceFolder,

		Some(7) => Target::Enum::Default,

		Some(8) => Target::Enum::Memory,

		_ => Target::Enum::User,
	}
}

/// Maps the legacy Sky/Wind target number (`0`/`1`/`2`) to Common's target.
fn TargetFromLegacy(Value:Option<u64>) -> Target::Enum {
	match Value {
		Some(1) => Target::Enum::Workspace,

		Some(2) => Target::Enum::WorkspaceFolder,

		_ => Target::Enum::User,
	}
}

/// Maps a legacy target value that may be a number or a variant name.
fn LegacyTargetOf(Value:Option<&Value>) -> Target::Enum {
	match Value {
		Some(Raw) if Raw.is_number() => TargetFromLegacy(Raw.as_u64()),

		Some(Raw) if Raw.is_string() => {
			match Raw.as_str().unwrap_or("") {
				"Workspace" | "workspace" => Target::Enum::Workspace,

				"WorkspaceFolder" | "workspaceFolder" | "workspacefolder" => {
					Target::Enum::WorkspaceFolder
				},

				"Memory" | "memory" => Target::Enum::Memory,

				"UserLocal" | "userLocal" => Target::Enum::UserLocal,

				_ => Target::Enum::User,
			}
		},

		_ => Target::Enum::User,
	}
}

/// Parses a serialized `Overrides::Struct` from an optional wire value.
fn OverridesOf(Value:Option<&Value>) -> Overrides::Struct {
	match Value {
		Some(Raw) if Raw.is_object() => {
			serde_json::from_value(Raw.clone()).unwrap_or_default()
		},

		Some(Raw) if Raw.is_string() => {
			Overrides::Struct {
				OverrideIdentifier:Raw.as_str().map(|Each| Each.to_string()),

				..Default::default()
			}
		},

		_ => Overrides::Struct::default(),
	}
}

/// Reads an optional boolean `scopeToLanguage` flag.
fn ScopeToLanguageOf(Value:Option<&Value>) -> Option<bool> {
	Value.and_then(Value::as_bool)
}

/// One normalized configuration update/remove request.
struct ConfigurationRequest {
	/// Dotted configuration key.
	Key:String,

	/// Value to write; `Null` removes the key in the provider.
	Value:Value,

	/// Destination scope.
	Target:Target::Enum,

	/// Resource/language overrides forwarded to the provider.
	Overrides:Overrides::Struct,

	/// Whether the write is scoped to the language override block.
	ScopeToLanguage:Option<bool>,
}

/// Parses the legacy `config.update` / `Configuration.Update` shapes.
fn LegacyRequestOf(Parameters:&Value) -> ConfigurationRequest {
	match Parameters.as_object() {
		Some(Object) => {
			let Key = Object
				.get("key")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			let Value_ = Object.get("value").cloned().unwrap_or(Value::Null);

			ConfigurationRequest {
				Key,

				Overrides:OverridesOf(Object.get("overrides")),

				ScopeToLanguage:ScopeToLanguageOf(
					Object.get("scopeToLanguage"),
				),

				Target:LegacyTargetOf(Object.get("target")),

				Value:Value_,
			}
		},

		None => {
			ConfigurationRequest {
				Key:StringAt(Parameters, 0),

				Overrides:OverridesOf(Parameters.get(3)),

				ScopeToLanguage:ScopeToLanguageOf(Parameters.get(4)),

				Target:LegacyTargetOf(Parameters.get(2)),

				Value:ValAt(Parameters, 1),
			}
		},
	}
}

/// Parses the MainThreadConfiguration positional shape.
fn MainThreadRequestOf(Parameters:&Value, Remove:bool) -> ConfigurationRequest {
	if let Some(Object) = Parameters.as_object() {
		let Key =
			Object.get("key").and_then(Value::as_str).unwrap_or("").to_string();

		let Value_ = if Remove {
			Value::Null
		} else {
			Object.get("value").cloned().unwrap_or(Value::Null)
		};

		return ConfigurationRequest {
			Key,

			Overrides:OverridesOf(Object.get("overrides")),

			ScopeToLanguage:ScopeToLanguageOf(Object.get("scopeToLanguage")),

			Target:TargetFromInternal(
				Object.get("target").and_then(Value::as_u64),
			),

			Value:Value_,
		};
	}

	let Target = TargetFromInternal(Parameters.get(0).and_then(Value::as_u64));

	let Key = StringAt(Parameters, 1);

	if Remove {
		ConfigurationRequest {
			Key,

			Overrides:OverridesOf(Parameters.get(2)),

			ScopeToLanguage:ScopeToLanguageOf(Parameters.get(3)),

			Target,

			Value:Value::Null,
		}
	} else {
		ConfigurationRequest {
			Key,

			Overrides:OverridesOf(Parameters.get(3)),

			ScopeToLanguage:ScopeToLanguageOf(Parameters.get(4)),

			Target,

			Value:ValAt(Parameters, 2),
		}
	}
}

/// Parses `Configuration.Update` from either the MainThreadConfiguration or the
/// legacy wire shape.
fn ConfigurationUpdateRequestOf(Parameters:&Value) -> ConfigurationRequest {
	if Parameters.is_object() {
		return LegacyRequestOf(Parameters);
	}

	let MainThreadShape = Parameters
		.get(0)
		.is_some_and(|Each| Each.is_number() || Each.is_null());

	if !MainThreadShape {
		return LegacyRequestOf(Parameters);
	}

	// The extHost sends five positional arguments for
	// `$updateConfigurationOption` and four for `$removeConfigurationOption`;
	// a four-element payload whose last entry is an object is an update with
	// omitted trailing flags. A two-element payload is always a remove, and a
	// three-element payload whose last entry is an overrides-only object (or
	// null) is a remove with omitted trailing flags.
	let Length = Parameters.as_array().map(|Each| Each.len()).unwrap_or(0);

	let Remove = match Length {
		2 => true,

		3 => {
			Parameters.get(2).is_some_and(|Each| {
				Each.is_null()
					|| Each.as_object().is_some_and(|Object| {
						!Object.is_empty()
							&& Object.keys().all(|Key| {
								matches!(
									Key.as_str(),
									"resource"
										| "overrideIdentifier"
										| "_resource"
										| "_overrideIdentifier"
								)
							})
					})
			})
		},

		4 => !Parameters.get(3).is_some_and(|Each| Each.is_object()),

		_ => false,
	};

	MainThreadRequestOf(Parameters, Remove)
}

/// Updates a configuration value through the provider. The provider itself
/// emits `sky://configuration/changed` and sends Cocoon the full configuration
/// snapshot plus change as `configuration.changed` once per successful write;
/// this effect does not duplicate either notification.
///
/// # Errors
///
/// Returns `Err(String)` when the provider update fails; emit and
/// notification failures are logged and do not change the result.
async fn UpdateConfigurationValueAndNotify(
	run_time:Arc<ApplicationRunTime>,

	Request:ConfigurationRequest,

	_log_prefix:&str,
) -> Result<Value, String> {
	let provider:Arc<dyn Configuration::Provider::Trait> =
		run_time.Environment.Require();

	// Initialized -> ValueUpdated: the provider persists the value (or updates
	// the in-memory layer), re-merges the effective configuration and notifies
	// Sky and Cocoon exactly once.
	let result = provider
		.UpdateConfigurationValue(
			Request.Key,
			Request.Value,
			Request.Target,
			Request.Overrides,
			Request.ScopeToLanguage,
		)
		.await;

	M!(result.map(|_| json!(null)) |> Text)
}

/// Parses an inspect request (`config.get` / `Configuration.Inspect`) from the
/// object `{ key | section, overrides? }` or positional `[key, overrides?]`
/// shape.
fn InspectRequestOf(Parameters:&Value) -> (String, Overrides::Struct) {
	if let Some(Object) = Parameters.as_object() {
		let Key = Object
			.get("key")
			.or_else(|| Object.get("section"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let Overrides = Object
			.get("overrides")
			.or_else(|| Object.get("scope"))
			.map(OverridesOf)
			.unwrap_or_default();

		return (Key, Overrides);
	}

	(StringAt(Parameters, 0), OverridesOf(Parameters.get(1)))
}

/// Inspects one configuration key for the requested overrides.
async fn InspectValue(
	run_time:&Arc<ApplicationRunTime>,

	Key:String,

	Overrides:Overrides::Struct,
) -> Result<Value, String> {
	let provider:Arc<dyn Configuration::Inspector::Trait> =
		run_time.Environment.Require();

	let result = provider.InspectConfigurationValue(Key, Overrides).await;

	M!(result
		.map(|Inspection| {
			Inspection
				.map(|Inspection| {
					serde_json::to_value(Inspection).unwrap_or(Value::Null)
				})
				.unwrap_or(Value::Null)
		})
		|> Text)
}

/// Builds the configuration effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// The effect resolves to `Err(String)` when inspection or update fails; emit
/// and notification failures are logged and ignored.
pub fn CreateEffect<R:Runtime>(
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
	use serde_json::json;

	use super::*;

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
}
