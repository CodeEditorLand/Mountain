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
//! - `Seed(<KeybindingState>) -> usize`: once per process, folds the derived
//!   `CONTRIBUTION_KEYBINDINGS` rows from the generated contribution registry
//!   into the keybinding state (manifest owner as source, `builtin` for
//!   source-scanned rows) so the state readers see the derived built-ins at
//!   startup.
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

/// Seeds the keybinding state once per process with the derived built-in
/// keybinding rows (`CONTRIBUTION_KEYBINDINGS` from the generated contribution
/// registry: built-in extension manifest keybindings and source keybindings).
/// Every row is registered with its manifest owner as the source, or `builtin`
/// for a source-scanned row, so the state readers see the complete derived
/// set at startup without waiting for an extension host to re-register it.
/// Returns the number of rows seeded (`0` when the seed already ran).
pub async fn Seed(
	Keybindings:&crate::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::KeybindingsKeybindingStateRow,
) -> usize {

	if Seeded.swap(true, std::sync::atomic::Ordering::AcqRel) {
		return 0;
	}

	let mut Count = 0usize;

	for Row in crate::Command::Registry::CONTRIBUTION_KEYBINDINGS {
		let Source = match Row.Owner.is_empty() {
			true => String::from("builtin"),

			false => Row.Owner.to_string(),
		};

		let When = match Row.When.is_empty() {
			true => None,

			false => Some(Row.When.to_string()),
		};

		#[cfg(not(feature = "ReactorKeybindings"))]
		Keybindings.AddKeybindingFromSource(
			Row.Command.to_string(),

			Row.Key.to_string(),

			When,

			Source,
		);

		#[cfg(feature = "ReactorKeybindings")]
		Keybindings
			.AddKeybindingFromSource(
				Row.Command.to_string(),

				Row.Key.to_string(),

				When,

				Source,
			)
			.await;

		Count += 1;
	}

	Count
}

/// Whether the derived built-in keybinding seed already ran in this process.
static Seeded:std::sync::atomic::AtomicBool =
	std::sync::atomic::AtomicBool::new(false);

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{AppHandle, Manager, Wry, command};

use crate::{RunTime::ApplicationRunTime::RunTimeApplicationRunTime as Runtime, dev_log};
