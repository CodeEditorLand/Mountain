//! Wire method: `localPty:updateProperty`.
//!
//! Persists terminal property updates (title, shell type) to the feature state
//! and emits `TerminalPropertyChanged` to Sky so the xterm tab label, icon, and
//! shell-integration features update live.

use std::sync::Arc;

use CommonLibrary::IPC::SkyEvent;
use serde_json::{Value, json};
use tauri::Emitter;

use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	IPC::WindServiceHandlers::Utilities::JSONValueHelpers::arg_u64,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

pub(crate) async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let TermID = arg_u64(&Arguments, 0);

	let PropID = arg_u64(&Arguments, 1);

	let PropValue =
		Arguments.get(2).and_then(Value::as_str).unwrap_or("").to_string();

	match (TermID == 0) || PropValue.is_empty() {
		true => return Ok(Value::Null),

		false => {},
	}

	match PropID {
		// Title (2) or OverrideName (3): persist + emit to Sky.
		2 | 3 => {
			{
				let Guard = RunTime
					.Environment
					.ApplicationState
					.Feature
					.Terminals
					.ActiveTerminals
					.lock();

				match Guard.get(&TermID) {
					Some(Entry) => {
						Entry.lock().Title = PropValue.clone();
					},

					None => {},
				}
			}

			dev_log!(
				"terminal",
				"localPty:updateProperty id={} prop={} title='{}'",
				TermID,
				PropID,
				PropValue
			);

			let _ = RunTime.Environment.ApplicationHandle.emit(
				SkyEvent::Enum::TerminalPropertyChanged.AsStr(),
				json!({
					"id": TermID,
					"property": PropID,
					"value": PropValue,
				}),
			);
		},

		// ShellType (5): store only; workbench derives its own icon.
		5 => {
			{
				let Guard = RunTime
					.Environment
					.ApplicationState
					.Feature
					.Terminals
					.ActiveTerminals
					.lock();

				match Guard.get(&TermID) {
					Some(Entry) => {
						Entry.lock().ShellType = Some(PropValue.clone());
					},

					None => {},
				}
			}

			dev_log!(
				"terminal",
				"localPty:updateProperty id={} shell_type='{}'",
				TermID,
				PropValue
			);
		},

		Other => {
			dev_log!(
				"terminal",
				"localPty:updateProperty id={} unknown_prop={} (no-op)",
				TermID,
				Other
			);
		},
	}

	Ok(Value::Null)
}
