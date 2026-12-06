//! Notification handlers: `registerCommand`, `unregisterCommand`.
//! Fire-and-forget variants called from `send_mountain_notification`.
use serde_json::Value;
use CommonLibrary::Command::Executor;
use CommonLibrary::Command::Executor::Trait as _;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

pub async fn HandleRegisterCommand(Params:Value, Environment:&MountainEnvironment) {
	let CommandID = Params
		.get("commandId")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let ExtensionID = Params
		.get("extensionId")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	match Environment.RegisterCommand(ExtensionID, CommandID.clone()).await {
		Ok(()) => {},

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] notification: registerCommand '{}' \
				 failed: {:?}",
				CommandID,
				Error
			)
		},
	}
}

pub async fn HandleUnregisterCommand(Params:Value, Environment:&MountainEnvironment) {
	let ExtensionID = Params
		.get("extensionId")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let CommandID = Params
		.get("commandId")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let _ = Environment.UnregisterCommand(ExtensionID, CommandID).await;
}
