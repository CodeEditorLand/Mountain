//! # LibraryMountain::Track::Webview::MountainWebviewPostMessageFromGuest: guest webview message forwarding
//!
//! ## Contract
//!
//! - `MountainWebviewPostMessageFromGuest(AppHandle, String, Value) ->
//!   Result<(), String>`: sends `$onDidReceiveMessage` with `[Handle, Message]`
//!   to `cocoon-main` through the IPC provider.
//! - `MUST` keep the function name `MountainWebviewPostMessageFromGuest`: it is
//!   the Tauri command wire name and its
//!   `__cmd__MountainWebviewPostMessageFromGuest` companion lives in this
//!   module.
//! - Refuses a provider or IPC error by logging it and returning `Err(String)`
//!   (mechanism: `match` on the notification `Result`).
//!
//! ## Limits
//!
//! - Sends a fire-and-forget notification; it does not await a reply.
//! - Does not validate `Handle` or `Message`.

/// A specific Tauri command handler for a Webview guest to post a message back
/// to the extension host.
///
/// # Errors
///
/// Returns the IPC error string when forwarding to Cocoon fails.
#[command]
pub async fn MountainWebviewPostMessageFromGuest(
	ApplicationHandle:AppHandle,

	Handle:String,

	Message:Value,
) -> Result<(), String> {

	match {
		let Eliminated:Arc<dyn IPC::Provider::Trait> = {
			let RunTime = ApplicationHandle
				.state::<Arc<ApplicationRunTime>>()
				.inner()
				.clone();

			RunTime.Environment.Require()
		};

		Eliminated
	}
	.SendNotificationToSideCar(
		"cocoon-main".into(),

		"$onDidReceiveMessage".into(),

		json!([Handle, Message]),
	)
	.await
	{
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

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	IPC,
	IPC::Provider::Trait as _,
};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager, command};

use crate::{
	ApplicationState::State::ApplicationState::Struct as ApplicationState,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
