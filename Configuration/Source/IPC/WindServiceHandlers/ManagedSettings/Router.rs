//! # LibraryMountain::IPC::WindServiceHandlers::ManagedSettings::Router: route managed-settings commands
//!
//! ## Contract
//!
//! - `route(<Command>, <Arguments>) -> Option<Result<Value, String>>`: routes
//!   `fileManagedSettings:getRawManagedSettings`,
//!   `fileManagedSettings:getManagedSettings`,
//!   `nativeManagedSettings:getManagedSettings` and
//!   `nativeManagedSettings:updatePolicyDefinitions` to their sibling handlers.
//! - Refuses any other command with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not interpret arguments; each handler owns its own argument handling.

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::ManagedSettings::{
		FileGetManaged::Fn as FileGetManaged,
		FileGetRaw::Fn as FileGetRaw,
		NativeGetManaged::Fn as NativeGetManaged,
		NativeUpdatePolicyDefinitions::Fn as NativeUpdatePolicyDefinitions,
	},
	dev_log,
};

/// Routes managed-settings commands. Returns `Some(result)` for handled
/// commands, `None` otherwise.
pub(crate) async fn route(
	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	match command {
		Store::Vocabulary::IPC::File_Managed_Settings_Get_Raw_Managed_Settings => {
			dev_log!("managedSettings", "{}", command);

			Some(FileGetRaw().await)
		},

		Store::Vocabulary::IPC::File_Managed_Settings_Get_Managed_Settings => {
			dev_log!("managedSettings", "{}", command);

			Some(FileGetManaged().await)
		},

		Store::Vocabulary::IPC::Native_Managed_Settings_Get_Managed_Settings => {
			dev_log!("managedSettings", "{}", command);

			Some(NativeGetManaged().await)
		},

		Store::Vocabulary::IPC::Native_Managed_Settings_Update_Policy_Definitions => {
			dev_log!("managedSettings", "{}", command);

			Some(NativeUpdatePolicyDefinitions(Arguments).await)
		},

		_ => None,
	}
}
