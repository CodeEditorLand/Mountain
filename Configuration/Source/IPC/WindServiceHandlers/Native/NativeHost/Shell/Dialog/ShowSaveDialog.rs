//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Dialog::ShowSaveDialog: native save dialog
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Arguments) -> Result<Value, String>`: opens a
//!   blocking Tauri save dialog on a worker thread with title from argument 0's
//!   `title` (default `"Save"`), `defaultPath` applied via `set_directory` and
//!   `filters` parsed through `NativeDialog::ParseDialogFilters::Fn` and
//!   applied via `Builder.add_filter`, returning `{canceled: false, filePath}`
//!   or `{canceled: true}`.
//! - Refuses a worker join failure when `Err` carries `"showSaveDialog join
//!   error: ..."` (mechanism: `Result` and `match`).
//!
//! ## Limits
//!
//! - Does not return a filename default; `defaultPath` is used as a directory,
//!   not a suggested file path.
//! - A cancelled dialog is `Ok({canceled: true})`, not an error.
//! - `buttonLabel`/`saveLabel` are ignored: `tauri-plugin-dialog` has no
//!   button-label API. Malformed or extension-less `filters` entries are
//!   skipped by `ParseDialogFilters`.

/// Opens a native save dialog and returns `{canceled, filePath}`.
///
/// # Errors
///
/// Returns `Err` when the dialog worker thread join fails.
pub async fn Fn(
	ApplicationHandle: AppHandle,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Options =
		(Arguments).get(0).cloned().unwrap_or(::serde_json::Value::Null);

	let Title = M!(Options |> Key("title") |> Texted |> Or("Save") |> Genic);

	let DefaultPath =
		M!(Options |> Key("defaultPath") |> Texted |> Map(|S| S.to_string()));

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
		Ok(Some(Path)) => Ok(json!({ "canceled": false, "filePath": Path })),

		Ok(None) => Ok(json!({ "canceled": true })),

		Err(Error) => Err(format!("showSaveDialog join error: {}", Error)),
	}
}

use serde_json::{Value, json};
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

use crate::IPC::WindServiceHandlers::Native::NativeDialog::ParseDialogFilters::Fn as ParseDialogFilters;
