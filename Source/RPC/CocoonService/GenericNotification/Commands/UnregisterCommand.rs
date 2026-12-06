//! Notification: `unregisterCommand`.
use serde_json::Value;
use CommonLibrary::Command::Executor;
use CommonLibrary::Command::Executor::Trait as _;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {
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
