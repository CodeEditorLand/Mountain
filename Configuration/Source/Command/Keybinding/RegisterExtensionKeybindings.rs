//! # LibraryMountain::Command::Keybinding::RegisterExtensionKeybindings: extension keybindings
//!
//! ## Contract
//!
//! - `RegisterExtensionKeybindings(<ApplicationHandle>, <ExtensionIdentifier>,
//!   <Keybindings>) -> Result<Value, String>`: registers runtime-contributed
//!   keybindings (`{key, command, when?}` array or single object) tagged with
//!   the extension id as source, returning `{success, registered, skipped}`.
//! - Refuses a non-object/non-array payload: `Err("Keybindings must be an
//!   object or an array of objects")` (mechanism: `match`); entries missing
//!   `key` or `command` are skipped and counted.
//!
//! ## Limits
//!
//! - Does not validate key expressions or when-clauses; `KeybindingState`
//!   stores them verbatim.
//! - Panics when no `Arc<ApplicationRunTime>` was managed into Tauri state.

#[command]
/// Registers runtime-contributed keybindings for an extension.
///
/// # Errors
///
/// Returns an error when `Keybindings` is neither an object nor an array.
///
/// # Panics
///
/// Panics when no `Arc<ApplicationRunTime>` was managed into Tauri state.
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

	let Entries:Vec<Value> = match Keybindings {
		Value::Array(Item) => Item,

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

				// Under `ReactorKeybindings` the state writer is async (it
				// awaits the keybinding actor's reply); default mode keeps
				// the original synchronous call.
				#[cfg(not(feature = "ReactorKeybindings"))]
				(&RunTime.Environment.ApplicationState.Feature.Keybindings)
					.AddKeybindingFromSource(
						Command.to_owned(),
						Key.to_owned(),
						When,
						ExtensionIdentifier.clone(),
					);

				#[cfg(feature = "ReactorKeybindings")]
				(&RunTime.Environment.ApplicationState.Feature.Keybindings)
					.AddKeybindingFromSource(
						Command.to_owned(),
						Key.to_owned(),
						When,
						ExtensionIdentifier.clone(),
					)
					.await;

				Registered += 1;
			},

			_ => {
				Skipped += 1;
			},
		}
	}

	Ok(json!({ "registered": Registered, "skipped": Skipped, "success": true }))
}

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Wry, command};

use crate::{RunTime::ApplicationRunTime::RunTimeApplicationRunTime as Runtime, dev_log};
