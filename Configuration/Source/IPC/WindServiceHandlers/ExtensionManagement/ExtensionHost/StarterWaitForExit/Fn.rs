//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::StarterWaitForExit::Fn::Fn: `extensionHostStarter:waitForExit` handler

/// Waits for the Cocoon PID to disappear or change, up to 30 s, and answers
/// the null exit-info shape.
pub async fn Fn(_Arguments: Vec<Value>) -> Result<Value, String> {
	let Started = match GetCocoonPID() {
		Some(PID) => PID,

		None => {
			return Ok(json!({ "code": null, "signal": null }));
		},
	};

	let Clock = Hosted::Time::System_Clock::System_Clock::New();

	let Deadline =
		Clock.Uptime().saturating_add(Duration::from_secs(Cap_Seconds));

	while Clock.Uptime() < Deadline {
		match GetCocoonPID() {
			Some(PID) if PID == Started => {
				tokio::time::sleep(Duration::from_millis(Poll_Millis)).await;
			},

			_ => {
				break;
			},
		}
	}

	Ok(json!({ "code": null, "signal": null }))
}

use std::time::Duration;

use serde_json::{Value, json};

use super::{
	Cap_Seconds::Const as Cap_Seconds,
	Poll_Millis::Const as Poll_Millis,
};
use crate::ProcessManagement::CocoonManagement::State::GetCocoonPID::Fn as GetCocoonPID;
