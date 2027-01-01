//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Dialog::ShowSaveDialogUI: bare path save dialog
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Arguments) -> Result<Value, String>`: opens a
//!   blocking Tauri save dialog on a worker thread with title from argument 0's
//!   `title` (default `"Save"`), `defaultPath` applied via `set_directory` and
//!   `filters` parsed through `NativeDialog::ParseDialogFilters::Fn` and
//!   applied via `Builder.add_filter`, returning the chosen path as a JSON
//!   string or `null` when cancelled.
//! - Refuses a worker join failure when `Err` carries
//!   `"UserInterface.ShowSaveDialog join error: ..."` (mechanism: `Result` and
//!   `match`).
//!
//! ## Limits
//!
//! - Does not return an object with `canceled`/`filePath`; a cancelled dialog
//!   is `null`.
//! - `defaultPath` is used as a directory, not a suggested file path.
//! - `buttonLabel`/`saveLabel` are ignored: `tauri-plugin-dialog` has no
//!   button-label API. Malformed or extension-less `filters` entries are
//!   skipped by `ParseDialogFilters`.

/// Opens a native save dialog and returns the chosen path string or `null`.
///
/// # Errors
///
/// Returns `Err` when the dialog worker thread join fails.
pub async fn Fn(
	ApplicationHandle: AppHandle,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Options = M!(Arguments |> First |> Clone |> Default);

	let Title = M!(Options |> Key("title") |> Texted |> Or("Save") |> Genic);

	let DefaultPath =
		M!(Options |> Key("defaultPath") |> Texted |> Map(str::to_string));

	let Handle = ApplicationHandle.clone();

	let FiltersForThread = ParseDialogFilters(&Options);

	match Hosted::Execution::Spawn::Blocking(
		Hosted::Execution::Lane::ExecutionLane::Background,
		move || -> Option<String> {
			let mut Builder = Handle.dialog().file().set_title(&Title);

			match DefaultPath.as_deref() {
				Some(Path) => {
					Builder = Builder.set_directory(Path);
				},

				None => {},
			}

			for Filter in &FiltersForThread {
				let ExtRefs: Vec<&str> =
					Filter.Extensions.iter().map(String::as_str).collect();

				Builder = Builder.add_filter(&Filter.Name, &ExtRefs);
			}

			Builder.blocking_save_file().map(|P| P.to_string())
		},
	)
	.await
	.await
	{
		Ok(Some(Path)) => Ok(json!(Path)),

		Ok(None) => {
			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"NativeHost:ShowSaveDialogUI",
				),
			)
		},

		Err(Error) => {
			Err(format!("UserInterface.ShowSaveDialog join error: {}", Error))
		},
	}
}

use serde_json::{Value, json};
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

use crate::IPC::WindServiceHandlers::Native::NativeDialog::ParseDialogFilters::Fn as ParseDialogFilters;
