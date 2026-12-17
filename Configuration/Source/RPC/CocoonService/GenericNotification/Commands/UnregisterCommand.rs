//! Notification: `unregisterCommand`.
use serde_json::Value;
use CommonLibrary::Command::{Executor, Executor::Trait as _};

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let ExtensionID =
		M!(Params |> Key("extensionId") |> Texted |> Or("") |> Genic);

	let CommandID = M!(Params |> Key("commandId") |> Texted |> Or("") |> Genic);

	let _ = Environment.UnregisterCommand(ExtensionID, CommandID).await;
}
