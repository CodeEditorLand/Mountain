//! # Mountain::IPC::WindServiceHandlers::Configuration::Router
//!
//! ## What this is
//!
//! Configuration command router: `configuration:get`/`:getValue`/`:lookup`,
//! `:update`/`:updateValue` (broadcasts `sky://configuration/changed`),
//! `:onDidChange` (ack null), `:inspect` (per-scope result, merged fallback),
//! `environment:get` and `workbench:getConfiguration`.
//!
//! ## What it refuses
//!
//! - Any other command: `None`; inspect errors: all-null scope object.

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
use tauri::Emitter;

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

/// Routes configuration, environment, and workbench-configuration commands.
/// Returns `Some(result)` for handled commands, `None` otherwise.
pub(crate) async fn route(
	RunTime:Arc<ApplicationRunTime>,

	ApplicationHandle:tauri::AppHandle,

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
			let result = ConfigurationUpdate(RunTime, Arguments).await;

			// On successful update, broadcast the change to Sky so
			// the workbench theme/settings UI reflects the new value
			// without a full reload.
			if result.is_ok() {
				let _ = ApplicationHandle
					.emit("sky://configuration/changed", json!({}));
			}

			Some(result)
		},

		// `ConfigurationService` listens for `onDidChange` from
		// the channel on the binary IPC rail. Mountain broadcasts
		// config changes via a Tauri event directly; ack the
		// channel-listen with Null so the ChannelClient doesn't
		// leak a pending promise.
		Store::Vocabulary::IPC::Configuration_On_Did_Change => {
			Some(Ok(Value::Null))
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

			let result = match Inspector
				.InspectConfigurationValue(
					Key.to_string(),
					Overrides::Struct::default(),
				)
				.await
			{
				Ok(Some(Result)) => {
					Ok(json!({
						"defaultValue": Result.DefaultValue,
						"memoryValue": Result.MemoryValue,
						"userValue": Result.UserValue,
						"value": Result.EffectiveValue,
						"workspaceFolderValue": Result.WorkSpaceFolderValue,
						"workspaceValue": Result.WorkSpaceValue,
					}))
				},

				Ok(None) => {
					// Key not found in any scope - fall back to merged value
					// so the Settings UI gets `undefined` rather than crashing.
					let Fallback =
						ConfigurationGet(RunTime.clone(), Arguments.clone())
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

					Ok(json!({
						"defaultValue": Value::Null,
						"memoryValue": Value::Null,
						"userValue": Value::Null,
						"value": Value::Null,
						"workspaceFolderValue": Value::Null,
						"workspaceValue": Value::Null,
					}))
				},
			};

			Some(result)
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
