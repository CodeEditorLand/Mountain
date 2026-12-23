//! # LibraryMountain::IPC::WindServiceHandlers::Configuration::Router: config dispatch
//!
//! ## Contract
//!
//! - `route(RunTime:Arc<ApplicationRunTime>,
//!   ApplicationHandle:tauri::AppHandle, command:&str, Arguments:Vec<Value>) ->
//!   Option<Result<Value, String>>`: dispatches the
//!   `configuration:get`/`:getValue`/`:lookup`, `:update`/`:updateValue`,
//!   `:onDidChange`, `:inspect`, `environment:get` and
//!   `workbench:getConfiguration` commands.
//! - `configuration:inspect` reads the key in argument 0 and the optional
//!   `Overrides::Struct` in argument 1, and answers the scope object `{ value,
//!   defaultValue, userValue, workspaceValue, workspaceFolderValue, memoryValue
//!   }`; when the provider has no per-scope entry it falls back to the merged
//!   value.
//! - `MUST` NOT emit `sky://configuration/changed` itself: the provider's
//!   `UpdateConfigurationValue` already emits it once per successful write
//!   (mechanism: delegate and return the result unchanged).
//! - `MUST` acknowledge `configuration:onDidChange` with `Value::Null`.
//! - Refuses any other command with `None` (mechanism: `match` `_` arm).
//! - Refuses `configuration:inspect` provider errors by returning an all-null
//!   scope object (mechanism: `match` on `Result`).
//!
//! ## Limits
//!
//! - Does not duplicate the provider's `sky://configuration/changed` emit.
//! - On `inspect` with no per-scope result, falls back to the merged
//!   `configuration:get` value and returns `Null` when that lookup fails.
//! - Does not verify the shape of the arguments before delegating.

use std::sync::Arc;

use Common::{
	Configuration,
	Configuration::{
		DTO::{Overrides, Overrides::Struct},
		Inspector::Trait as _,
	},
	Environment::Requires::Trait as _,
};
use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Configuration::{
		EnvironmentGet::Fn as EnvironmentGet,
		Get::Fn as ConfigurationGet,
		Update::Fn as ConfigurationUpdate,
		Workbench::Fn as WorkbenchConfiguration,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Builds the all-null scope object answered when inspection fails.
fn NullScope() -> Value {
	json!({
		"defaultValue": Value::Null,
		"memoryValue": Value::Null,
		"userValue": Value::Null,
		"value": Value::Null,
		"workspaceFolderValue": Value::Null,
		"workspaceValue": Value::Null,
	})
}

/// Projects one inspected result into the scope object the workbench reads.
fn ScopeObject(Result:&Configuration::DTO::InspectResult::Struct) -> Value {
	json!({
		"defaultValue": Result.DefaultValue,
		"memoryValue": Result.MemoryValue,
		"userValue": Result.UserValue,
		"value": Result.EffectiveValue,
		"workspaceFolderValue": Result.WorkSpaceFolderValue,
		"workspaceValue": Result.WorkSpaceValue,
	})
}

/// Routes configuration, environment, and workbench-configuration commands.
///
/// Returns `Some(result)` for handled commands, `None` otherwise.
pub(crate) async fn route(
	RunTime:Arc<ApplicationRunTime>,

	_ApplicationHandle:tauri::AppHandle,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	match command {
		// --- configuration:get family ---
		Store::Vocabulary::IPC::Configuration_Get
		| Store::Vocabulary::IPC::Configuration_Get_Value
		| Store::Vocabulary::IPC::Configuration_Lookup => {
			Some(ConfigurationGet(RunTime, Arguments).await)
		},

		// --- configuration:update family ---
		Store::Vocabulary::IPC::Configuration_Update
		| Store::Vocabulary::IPC::Configuration_Update_Value => {
			// The provider's update path emits `sky://configuration/changed`
			// once and notifies Cocoon; do not emit a second copy here.
			Some(ConfigurationUpdate(RunTime, Arguments).await)
		},

		// `ConfigurationService` listens for `onDidChange` from
		// the channel on the binary IPC rail. Mountain broadcasts
		// config changes via a Tauri event directly; ack the
		// channel-listen with Null so the ChannelClient doesn't
		// leak a pending promise.
		Store::Vocabulary::IPC::Configuration_On_Did_Change => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Configuration:Router",
			)))
		},

		// `configuration:inspect` is `IConfigurationService.inspect(key)`.
		// VS Code destructures `{ value, defaultValue, userValue,
		// workspaceValue, workspaceFolderValue, memoryValue }` from
		// the result. `InspectConfigurationValue` reads each scope
		// individually so the Settings UI can show which scope is
		// overriding a given key.
		Store::Vocabulary::IPC::Configuration_Inspect => {
			dev_log!(
				"config",
				"{}",
				Store::Vocabulary::IPC::Configuration_Inspect
			);

			let Key = M!(Arguments |> Key(0) |> Texted |> Default);

			let Inspector:Arc<dyn Configuration::Inspector::Trait> =
				RunTime.Environment.Require();

			let Overrides = Arguments
				.get(1)
				.filter(|Each| Each.is_object())
				.cloned()
				.and_then(|Each| {
					serde_json::from_value::<Overrides::Struct>(Each).ok()
				})
				.unwrap_or_default();

			Some(
				match Inspector
					.InspectConfigurationValue(Key.to_string(), Overrides)
					.await
				{
					Ok(Some(Result)) => Ok(ScopeObject(&Result)),

					Ok(None) => {
						// Key not found in any scope - fall back to the merged
						// value (or Null when that lookup fails) so the
						// Settings UI still gets a scope object.
						let Fallback = ConfigurationGet(
							RunTime.clone(),
							Arguments.clone(),
						)
						.await
						.unwrap_or(Value::Null);

						Ok(json!({
							"defaultValue": Fallback,
							"memoryValue": Value::Null,
							"userValue": Value::Null,
							"value": Fallback,
							"workspaceFolderValue": Value::Null,
							"workspaceValue": Value::Null,
						}))
					},

					Err(Error) => {
						dev_log!(
							"config",
							"warn: configuration:inspect error for '{}': {}",
							Key,
							Error
						);

						Ok(NullScope())
					},
				},
			)
		},

		// --- environment:get ---
		Store::Vocabulary::IPC::Environment_Get => {
			Some(EnvironmentGet(RunTime, Arguments).await)
		},

		// --- workbench:getConfiguration ---
		Store::Vocabulary::IPC::Workbench_Get_Configuration => {
			Some(WorkbenchConfiguration(RunTime, Arguments).await)
		},

		_ => None,
	}
}
