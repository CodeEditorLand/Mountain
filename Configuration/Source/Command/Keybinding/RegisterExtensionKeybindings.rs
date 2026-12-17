//! # Mountain::Command::Keybinding::RegisterExtensionKeybindings
//!
//! ## What this is
//!
//! Tauri command `RegisterExtensionKeybindings`: registers runtime-contributed
//! keybindings (`{key, command, when?}` array or single object) tagged with the
//! extension id for `dynamic:<extension>` source reporting, returning
//! `{success, registered, skipped}`.
//!
//! ## What it refuses
//!
//! - A non-object/non-array payload: `"Keybindings must be an object or an
//!   array of objects"`; entries missing `key` or `command` are skipped and
//!   counted.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Wry, command};

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime as Runtime,
	dev_log,
};

#[command]
/// Registers extension keybindings.
pub async fn RegisterExtensionKeybindings(
	ApplicationHandle:AppHandle<Wry>,

	ExtensionIdentifier:String,

	Keybindings:Value,
) -> Result<Value, String> {
	dev_log!(
		"keybinding",
		"registering keybindings for extension: {}",
		ExtensionIdentifier
	);

	let RunTime = ApplicationHandle.state::<Arc<Runtime>>().inner().clone();

	let Registry = &RunTime.Environment.ApplicationState.Feature.Keybindings;

	let Entries:Vec<Value> = match Keybindings {
		Value::Array(Items) => Items,

		Single @ Value::Object(_) => vec![Single],

		_ => {
			return Err("Keybindings must be an object or an array of objects"
				.to_string());
		},
	};

	let mut Registered = 0usize;

	let mut Skipped = 0usize;

	for Entry in &Entries {
		let Key = M!(Entry |> Key("key") |> Texted);

		let Command = M!(Entry |> Key("command") |> Texted);

		match (Key, Command) {
			(Some(Key), Some(Command)) => {
				let When =
					M!(Entry |> Key("when") |> Texted |> Map(str::to_owned));

				Registry.AddKeybindingFromSource(
					Command.to_owned(),
					Key.to_owned(),
					When,
					ExtensionIdentifier.clone(),
				);

				Registered += 1;
			},

			_ => {
				Skipped += 1;
			},
		}
	}

	Ok(json!({ "success": true, "registered": Registered, "skipped": Skipped }))
}
