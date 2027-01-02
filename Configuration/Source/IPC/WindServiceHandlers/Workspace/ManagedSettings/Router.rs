//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Router: route managed-settings commands
//!
//! ## Contract
//!
//! - `route(<Command>, <Arguments>) -> Option<Result<Value, String>>`: routes
//!   `fileManagedSettings:getRawManagedSettings`,
//!   `fileManagedSettings:getManagedSettings`,
//!   `nativeManagedSettings:getManagedSettings` and
//!   `nativeManagedSettings:updatePolicyDefinitions` to their sibling handlers,
//!   plus the handler-registry aliases `managedSettings:fileGetRaw`,
//!   `managedSettings:fileGetManaged`, `managedSettings:nativeGetManaged` and
//!   `managedSettings:nativeUpdatePolicyDefinitions`.
//! - Refuses any other command with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not interpret arguments; each handler owns its own argument handling.

/// Routes managed-settings commands. Returns `Some(result)` for handled
/// commands, `None` otherwise.
pub(crate) async fn route(
	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	match command {
		Store::Foundation::Vocabulary::IPC::File_Managed_Settings::Get_Raw_Managed_Settings::Const => {
			dev_log!("managedSettings", "{}", command);

			Some(FileGetRaw().await)
		},

		Store::Foundation::Vocabulary::IPC::File_Managed_Settings::Get_Managed_Settings::Const => {
			dev_log!("managedSettings", "{}", command);

			Some(FileGetManaged().await)
		},

		Store::Foundation::Vocabulary::IPC::Native_Managed_Settings::Get_Managed_Settings::Const => {
			dev_log!("managedSettings", "{}", command);

			Some(NativeGetManaged().await)
		},

		Store::Foundation::Vocabulary::IPC::Native_Managed_Settings::Update_Policy_Definitions::Const => {
			dev_log!("managedSettings", "{}", command);

			Some(NativeUpdatePolicyDefinitions(Arguments).await)
		},

		// Handler-registry aliases for the same four atoms.
		"managedSettings:fileGetRaw" => {
			dev_log!("managedSettings", "{}", command);

			Some(FileGetRaw().await)
		},

		"managedSettings:fileGetManaged" => {
			dev_log!("managedSettings", "{}", command);

			Some(FileGetManaged().await)
		},

		"managedSettings:nativeGetManaged" => {
			dev_log!("managedSettings", "{}", command);

			Some(NativeGetManaged().await)
		},

		"managedSettings:nativeUpdatePolicyDefinitions" => {
			dev_log!("managedSettings", "{}", command);

			Some(NativeUpdatePolicyDefinitions(Arguments).await)
		},

		_ => None,
	}
}

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Workspace::ManagedSettings::{
		FileGetManaged::Fn as FileGetManaged,
		FileGetRaw::Fn as FileGetRaw,
		NativeGetManaged::Fn as NativeGetManaged,
		NativeUpdatePolicyDefinitions::Fn as NativeUpdatePolicyDefinitions,
	},
	dev_log,
};
