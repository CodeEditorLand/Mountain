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
//!   succeeded) -> `ConfigurationChanged` (one full `IConfigurationInitData`
//!   snapshot plus vanilla `IConfigurationChange { keys, overrides }` sent to
//!   Cocoon as `configuration.changed`, and `sky://configuration/changed`
//!   emitted for Sky). A failed provider write stays at `Initialized` and
//!   emits nothing.
//! - Invariant: every successful update produces a full configuration snapshot
//!   (`defaults`, `userLocal`, `workspace`, per-folder `folders` and language
//!   `overrides`) and one change `{ keys, overrides }`. The provider write's
//!   own full-snapshot sender reports the same change; Cocoon
//!   `Protocol/Reverse` de-duplicates identical consecutive accepts so
//!   `onDidChangeConfiguration` fires once.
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
//!   provider and reported in `change.overrides` as
//!   `[[identifier, [key]]]`; `scopeToLanguage: false` drops the language
//!   identifier so the write targets the base key.
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not roll back or report notification failures; only the provider
//!   update error is returned.
//! - Does not add a `workspaceFolder` scope field beyond vanilla
//!   `IConfigurationInitData`'s per-folder `folders` pairs; the provider still
//!   writes `WorkspaceFolder` to the first open folder.
//! - Does not fire when the provider rejects the write (`Default`/`Policy`,
//!   missing paths or folders, or serialization failures).
//! - Does not derive a target when the extHost sends `null` (omitted target);
//!   defaults to `Target::Enum::User` instead of vanilla's resource/workspace
//!   derivation.
//! - Does not replicate vanilla's `scopeToLanguage: undefined` fallback that
//!   drops a language override when no existing override exists; an explicit
//!   `overrideIdentifier` is always honored unless `scopeToLanguage` is
//!   `false`.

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
		CreateEffectForRequest::Utilities::Params::{
			StrObjOrPos,
			StringAt,
			ValAt,
		},
		MappedEffectType::MappedEffect,
	},
	dev_log,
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

		None => ConfigurationRequest {
			Key:StringAt(Parameters, 0),

			Overrides:OverridesOf(Parameters.get(3)),

			ScopeToLanguage:ScopeToLanguageOf(Parameters.get(4)),

			Target:LegacyTargetOf(Parameters.get(2)),

			Value:ValAt(Parameters, 1),
		},
	}
}

/// Parses the MainThreadConfiguration positional shape.
fn MainThreadRequestOf(Parameters:&Value, Remove:bool) -> ConfigurationRequest {
	if let Some(Object) = Parameters.as_object() {
		let Key = Object
			.get("key")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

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

	let Target =
		TargetFromInternal(Parameters.get(0).and_then(Value::as_u64));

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
	// omitted trailing flags.
	let Length = Parameters.as_array().map(|Each| Each.len()).unwrap_or(0);

	let Remove = Length == 4
		&& !Parameters.get(3).is_some_and(|Each| Each.is_object());

	MainThreadRequestOf(Parameters, Remove)
}

/// Updates a configuration value through the provider and, on success, emits
/// `sky://configuration/changed` and sends Cocoon the full configuration
/// snapshot plus change as `configuration.changed`.
///
/// # Errors
///
/// Returns `Err(String)` when the provider update fails; emit and
/// notification failures are logged and do not change the result.
async fn UpdateConfigurationValueAndNotify(
	run_time:Arc<ApplicationRunTime>,

	Request:ConfigurationRequest,

	log_prefix:&str,
) -> Result<Value, String> {
	use tauri::Emitter;

	let provider:Arc<dyn Configuration::Provider::Trait> =
		run_time.Environment.Require();

	let KeyForEvents = Request.Key.clone();

	let mut Overrides = Request.Overrides;

	if Request.ScopeToLanguage == Some(false) {
		Overrides.OverrideIdentifier = None;
	}

	let LanguageOverride = Overrides
		.OverrideIdentifier
		.clone()
		.filter(|Identifier| !Identifier.is_empty());

	// Initialized -> ValueUpdated: the provider persists the value (or updates
	// the in-memory layer) and re-merges the effective configuration.
	let result = provider
		.UpdateConfigurationValue(
			Request.Key,
			Request.Value,
			Request.Target,
			Overrides,
			Request.ScopeToLanguage,
		)
		.await;

	if result.is_ok() {
		// ValueUpdated -> ConfigurationChanged: emit the Sky refresh and send
		// Cocoon one full IConfigurationInitData snapshot plus the change.
		let Payload = json!({
			"affected": [KeyForEvents.clone()],
			"keys": [KeyForEvents.clone()],
		});

		match run_time
			.Environment
			.ApplicationHandle
			.clone()
			.emit("sky://configuration/changed", Payload)
		{
			Err(Error) => {
				dev_log!(
					"config",
					"warn: [{}] sky://configuration/changed emit failed: {}",
					log_prefix,
					Error
				);
			},

			Ok(_) => {},
		}

		let ChangeOverrides = match LanguageOverride {
			Some(Identifier) => json!([[Identifier, [KeyForEvents.clone()]]]),

			None => json!([]),
		};

		crate::ProcessManagement::InitializationData::SendCocoonConfigurationChanged(
			run_time.Environment.as_ref(),

			vec![KeyForEvents],

			ChangeOverrides,
		)
		.await;
	}

	M!(result.map(|_| json!(null)) |> Text)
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
				let provider:Arc<dyn Configuration::Inspector::Trait> =
					run_time.Environment.Require();

				let Key = StrObjOrPos(&Parameters, "key", 0).to_string();

				let result = provider
					.InspectConfigurationValue(Key, Default::default())
					.await;

				M!(result
					.map(|Inspection| {
						serde_json::to_value(Inspection).unwrap_or(Value::Null)
					})
					|> Text)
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
				let provider:Arc<dyn Configuration::Inspector::Trait> =
					run_time.Environment.Require();

				let section = StringAt(&Parameters, 0);

				let result = provider
					.InspectConfigurationValue(section, Default::default())
					.await;

				M!(result
					.map(|Inspection| {
						serde_json::to_value(Inspection).unwrap_or(Value::Null)
					})
					|> Text)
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
