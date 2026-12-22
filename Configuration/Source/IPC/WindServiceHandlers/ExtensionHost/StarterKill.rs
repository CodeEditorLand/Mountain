//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionHost::StarterKill: `extensionHostStarter:kill` handler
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

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Utilities::JSONValueHelpers::ArgString,
	ProcessManagement::CocoonManagement,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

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

	CocoonManagement::HardKillCocoon().await;

	match CocoonManagement::InitializeCocoon(
		&ApplicationHandle,

		&RunTime.Environment,
	)
	.await
	{
		Ok(_) => {
			Store::Discard::Ack(Store::Discard::Reason::New(
				"ExtensionHost:StarterKill",
			))
		},

		Err(Error) => {
			Err(format!(
				"extensionHostStarter:kill: Cocoon did not relaunch: {Error:?}"
			))
		},
	}
}
