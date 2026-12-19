//! # Mountain::IPC::WindServiceHandlers::NativeHost::ShowSaveDialog: native save dialog
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Arguments) -> Result<Value, String>`: opens a
//!   blocking Tauri save dialog on a worker thread with title from argument 0's
//!   `title` (default `"Save"`) and `defaultPath` applied via `set_directory`,
//!   returning `{canceled: false, filePath}` or `{canceled: true}`.
//! - Refuses a worker join failure when `Err` carries `"showSaveDialog join
//!   error: ..."` (mechanism: `Result` and `match`).
//!
//! ## Limits
//!
//! - Does not return a filename default; `defaultPath` is used as a directory,
//!   not a suggested file path.
//! - A cancelled dialog is `Ok({canceled: true})`, not an error.

use serde_json::{Value, json};
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

/// Opens a native save dialog and returns `{canceled, filePath}`.
///
/// # Errors
///
/// Returns `Err` when the dialog worker thread join fails.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Options =
		(Arguments).get(0).cloned().unwrap_or(::serde_json::Value::Null);

	let Title = M!(Options |> Key("title") |> Texted |> Or("Save") |> Genic);

	let DefaultPath =
		M!(Options |> Key("defaultPath") |> Texted |> Map(|S| S.to_string()));

	let Handle = ApplicationHandle.clone();

	let Joined = tokio::task::spawn_blocking(move || -> Option<String> {
		let mut Builder = Handle.dialog().file().set_title(&Title);

		match DefaultPath.as_deref() {
			Some(Path) => {
				Builder = Builder.set_directory(Path);
			},

			None => {},
		}

		Builder.blocking_save_file().map(|P| P.to_string())
	})
	.await;

	match Joined {
		Ok(Some(Path)) => Ok(json!({ "canceled": false, "filePath": Path })),

		Ok(None) => Ok(json!({ "canceled": true })),

		Err(Error) => Err(format!("showSaveDialog join error: {}", Error)),
	}
}
