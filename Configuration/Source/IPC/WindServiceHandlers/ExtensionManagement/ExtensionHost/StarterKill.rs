//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::StarterKill: `extensionHostStarter:kill` handler
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, RunTime, Arguments) -> Result<Value, String>`:
//!   hard-kills Cocoon and relaunches it, answering `null` on success.
//! - Refuses a failed relaunch with `"extensionHostStarter:kill: Cocoon did not
//!   relaunch: ..."` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not report whether a Cocoon was running before the kill; a kill with
//!   none simply launches one.
//! - Does not use the host id argument beyond logging.

/// Hard-kills Cocoon and relaunches it, answering `null` on success.
///
/// # Errors
///
/// Returns an error string when Cocoon fails to relaunch after the kill.
pub async fn Fn(
	ApplicationHandle:tauri::AppHandle,

	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let HostID = ArgString(&Arguments, 0);

	dev_log!(
		"exthost",

		"extensionHostStarter:kill host={} - restarting Cocoon",

		match HostID.is_empty() {
			true => "-",

			false => HostID.as_str(),
		}
	);

	CocoonManagement::Lifecycle::HardKillCocoon::Fn().await;

	match CocoonManagement::Lifecycle::InitializeCocoon::Fn(
		&ApplicationHandle,

		&RunTime.Environment,
	)
	.await
	{
		Ok(_) => {
			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"ExtensionHost:StarterKill",
				),
			)
		},

		Err(Error) => {
			Err(format!(
				"extensionHostStarter:kill: Cocoon did not relaunch: {Error:?}"
			))
		},
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	ProcessManagement::CocoonManagement,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
