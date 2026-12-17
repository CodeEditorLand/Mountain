//! Notification: `registerCommand`.
use serde_json::Value;
use CommonLibrary::Command::{Executor, Executor::Trait as _};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let CommandID = M!(Texted(Params, "commandId", "")).to_string();

	let ExtensionID = M!(Texted(Params, "extensionId", "")).to_string();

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
