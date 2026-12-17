//! Notification: `unregisterCommand`.
use serde_json::Value;
use CommonLibrary::Command::{Executor, Executor::Trait as _};

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let ExtensionID = M!(Texted(Params, "extensionId", "")).to_string();

	let CommandID = M!(Texted(Params, "commandId", "")).to_string();

	let _ = Environment.UnregisterCommand(ExtensionID, CommandID).await;
}
