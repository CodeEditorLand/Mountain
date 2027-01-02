//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Configuration::Router::route::Fn: routes configuration, environment, and workbench-configuration commands

/// Routes configuration, environment, and workbench-configuration commands.
///
/// Returns `Some(result)` for handled commands, `None` otherwise.
pub(crate) async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	_ApplicationHandle: tauri::AppHandle,

	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	match command {
		// --- configuration:get family ---
		Store::Foundation::Vocabulary::IPC::Configuration::Get::Const
		| Store::Foundation::Vocabulary::IPC::Configuration::Get_Value::Const
		| Store::Foundation::Vocabulary::IPC::Configuration::Lookup::Const => {
			Some(ConfigurationGet(RunTime, Arguments).await)
		},

		// --- configuration:update family ---
		Store::Foundation::Vocabulary::IPC::Configuration::Update::Const
		| Store::Foundation::Vocabulary::IPC::Configuration::Update_Value::Const => {
			// The provider's update path emits `sky://configuration/changed`
			// once and notifies Cocoon; do not emit a second copy here.
			Some(ConfigurationUpdate(RunTime, Arguments).await)
		},

		// `ConfigurationService` listens for `onDidChange` from
		// the channel on the binary IPC rail. Mountain broadcasts
		// config changes via a Tauri event directly; ack the
		// channel-listen with Null so the ChannelClient doesn't
		// leak a pending promise.
		Store::Foundation::Vocabulary::IPC::Configuration::On_Did_Change::Const => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Configuration:Router",
				),
			))
		},

		// `configuration:inspect` is `IConfigurationService.inspect(key)`.
		// VS Code destructures `{ value, defaultValue, userValue,
		// workspaceValue, workspaceFolderValue, memoryValue }` from
		// the result. `InspectConfigurationValue` reads each scope
		// individually so the Settings UI can show which scope is
		// overriding a given key.
		Store::Foundation::Vocabulary::IPC::Configuration::Inspect::Const => {
			dev_log!(
				"config",

				"{}",

				Store::Foundation::Vocabulary::IPC::Configuration::Inspect::Const
			);

			let Key = M!(Arguments |> Key(0) |> Texted |> Default);

			let Inspector: Arc<
				dyn Configuration::Inspector::ConfigurationInspector,

			> = RunTime.Environment.Require();

			let Overrides = Arguments
				.get(1)
				.filter(|Each| Each.is_object())
				.cloned()
				.and_then(|Each| {
					serde_json::from_value::<Overrides::DTOOverrides>(Each).ok()
				})
				.unwrap_or_default();

			Some(
				match Inspector
					.InspectConfigurationValue(Key.to_string(), Overrides)
					.await
				{
					Ok(Some(Result)) => Ok(super::ScopeObject::Fn(&Result)),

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

						Ok(super::NullScope::Fn())
					},
				},
			)
		},

		// --- environment:get ---
		Store::Foundation::Vocabulary::IPC::Environment::Get::Const => {
			Some(EnvironmentGet(RunTime, Arguments).await)
		},

		// --- workbench:getConfiguration ---
		Store::Foundation::Vocabulary::IPC::Workbench::Get_Configuration::Const => {
			Some(WorkbenchConfiguration(RunTime, Arguments).await)
		},

		_ => None,
	}
}

use std::sync::Arc;

use Common::{
	Configuration,
	Configuration::{
		DTO::{Overrides, Overrides::DTOOverrides},
		Inspector::ConfigurationInspector as _,
	},
	Environment::Requires::EnvironmentRequires as _,
};
use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Editor::Configuration::{
		EnvironmentGet::Fn as EnvironmentGet,
		Get::Fn as ConfigurationGet,
		Update::Fn as ConfigurationUpdate,
		Workbench::Fn as WorkbenchConfiguration,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
