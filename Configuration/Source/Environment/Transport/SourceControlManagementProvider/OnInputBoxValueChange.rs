//! # LibraryMountain::Environment::Transport::SourceControlManagementProvider::OnInputBoxValueChange: fn

/// Updates the provider's stored input-box value and notifies the extension
/// host that the workbench input box changed.
///
/// State machine: `InputBoxIdle` (no matching provider / unchanged value) ->
/// `ValueChanged` (the provider's `InputBox.Value` is updated, creating the
/// input box when the extension has not registered one yet) -> `Notified`
/// (`$onInputBoxValueChange` is sent to `cocoon-main`).
///
/// # Errors
///
/// Returns the IPC error when the `$onInputBoxValueChange` notification cannot
/// be sent to the extension host.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	ProviderHandle:u32,

	Value:String,
) -> Result<Value, Error_Common::Enum> {
	#[cfg(not(feature = "ReactorDiagnostics"))]
	let Previous =
		UpdateInputBoxValue::Fn(Environment, ProviderHandle, Value.clone());

	#[cfg(feature = "ReactorDiagnostics")]
	let Previous =
		UpdateInputBoxValue::Fn(Environment, ProviderHandle, Value.clone())
			.await;

	let Changed = match &Previous {
		Some(PreviousValue) => PreviousValue.as_deref() != Some(Value.as_str()),

		None => true,
	};

	// `ValueChanged -> Notified`: deliver the workbench input-box value to the
	// ext host so `SourceControlInputBox.value` and `onDidChange` stay live.
	// An unchanged value (for example the echo of an extension-written value
	// that `$scm:setInputBoxValue` already stored) stays in `InputBoxIdle`.
	if Changed {
		{
			let Eliminated:Arc<dyn IPC::Provider::Trait> =
				Environment.Require();

			Eliminated
		}
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),
			"$onInputBoxValueChange".to_string(),
			json!([ProviderHandle, Value.clone()]),
		)
		.await?;
	}

	Ok(json!({
		"handle": ProviderHandle,
		"notified": Changed,
		"phase": if Changed { "Notified" } else { "InputBoxIdle" },
		"value": Value,
	}))
}

use std::sync::{Arc, atomic::Ordering as AtomicOrdering};

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
	SourceControlManagement,
	SourceControlManagement::{
		DTO::{
			Create,
			Group,
			GroupUpdate,
			InputBox,
			Provider,
			QuickDiff,
			Resource,
			Update,
		},
		Provider::Trait as _,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;

use super::{
	super::super::{MountainEnvironment::MountainEnvironment, Utility},
	UpdateInputBoxValue,
};
use crate::dev_log;
