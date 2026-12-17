//! # Mountain::Track::Webview::MountainWebviewPostMessageFromGuest
//!
//! ## What this is
//!
//! Tauri command `MountainWebviewPostMessageFromGuest`: forwards a guest
//! webview message to Cocoon as `$onDidReceiveMessage` with `[handle,
//! message]`.
//!
//! ## What it refuses
//!
//! - Provider or IPC errors: logged and returned as strings.

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	IPC,
	IPC::Provider::Trait as _,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, command};

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// A specific Tauri command handler for a Webview guest to post a message back
/// to the extension host.
#[command]
pub async fn MountainWebviewPostMessageFromGuest(
	ApplicationHandle:AppHandle,

	Handle:String,

	Message:Value,
) -> Result<(), String> {
	let IPC:Arc<dyn IPC::Provider::Trait> = {
		let RunTime = ApplicationHandle
			.state::<Arc<ApplicationRunTime>>()
			.inner()
			.clone();

		RunTime.Environment.Require()
	};

	let RPCResult = IPC
		.SendNotificationToSideCar(
			"cocoon-main".into(),
			"$onDidReceiveMessage".into(),
			json!([Handle, Message]),
		)
		.await;

	match RPCResult {
		Err(Error) => {
			dev_log!(
				"ipc",
				"error: [Track/Webview] Failed to forward webview message to \
				 Cocoon: {}",
				Error
			);

			return Err(Error.to_string());
		},

		Ok(_) => {},
	}

	Ok(())
}
