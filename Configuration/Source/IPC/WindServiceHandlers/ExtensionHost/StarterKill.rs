//! # Mountain::IPC::WindServiceHandlers::ExtensionHost::StarterKill
//!
//! ## What this is
//!
//! Wire method `extensionHostStarter:kill`: tears the Cocoon extension host
//! down and launches it again so the workbench's "Restart Extension Host"
//! reloads every extension from a fresh process. A kill with no running
//! Cocoon just launches one.
//!
//! ## What it refuses
//!
//! - A launch failure after the kill: returned as an error string naming the
//!   failure, never swallowed - the caller learns the host did not come back.

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Utilities::JSONValueHelpers::ArgString,
	ProcessManagement::CocoonManagement,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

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
		Ok(_) => Ok(Value::Null),

		Err(Error) => {
			Err(format!(
				"extensionHostStarter:kill: Cocoon did not relaunch: {Error:?}"
			))
		},
	}
}
