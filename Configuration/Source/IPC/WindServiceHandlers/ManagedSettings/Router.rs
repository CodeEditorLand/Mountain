//! # Mountain::IPC::WindServiceHandlers::ManagedSettings::Router
//!
//! ## What this is
//!
//! Managed-settings command router: dispatches the two desktop workbench
//! channels `fileManagedSettings:*` (`getRawManagedSettings`,
//! `getManagedSettings`) and `nativeManagedSettings:*` (`getManagedSettings`,
//! `updatePolicyDefinitions`) to the sibling atomic handlers.
//!
//! ## What it refuses
//!
//! - Any other command: `None`.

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
