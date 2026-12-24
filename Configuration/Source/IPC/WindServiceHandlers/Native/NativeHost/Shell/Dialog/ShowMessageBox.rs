//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Dialog::ShowMessageBox: shows a modal dialog
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Arguments) -> Result<Value, String>`: reads
//!   `message`, optional `title`, optional `detail` and `type` from argument 0,
//!   shows a blocking `tauri_plugin_dialog` message dialog on a worker thread
//!   (`warning`/`warn` -> warning, `error` -> error, else info; a `detail` is
//!   appended to the message body) and returns `{response: 0}` for OK or
//!   `{response: 1}` when dismissed.
//! - Refuses a worker join failure when `Err` carries `"showMessageBox join
//!   error: ..."` (mechanism: `Result` and `match`).
//!
//! ## Limits
//!
//! - Always answers `Ok` for a user dismissal; only a thread join failure is an
//!   `Err`.
//! - Missing or non-string options fall back to empty strings and info kind.

use serde_json::{Value, json};
use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

/// Shows a modal message dialog and returns its response code.
///
/// # Errors
///
/// Returns `Err` when the dialog worker thread join fails.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Options = M!(Arguments |> Key(0) |> Clone |> Default);

	let Message = M!(Options |> Key("message") |> Texted |> Or("") |> Genic);

	let Detail = M!(Options |> Key("detail") |> Texted |> Map(str::to_string));

	let DialogType = M!(
		Options
			|> Key("type")
			|> Texted
			|> Map(|S| S.to_lowercase())
			|> Default
	);

	let Title = M!(Options |> Key("title") |> Texted |> Or("") |> Genic);

	let Kind = match DialogType.as_str() {
		"warning" | "warn" => MessageDialogKind::Warning,

		"error" => MessageDialogKind::Error,

		_ => MessageDialogKind::Info,
	};

	let Handle = ApplicationHandle.clone();

	match tokio::task::spawn_blocking(move || -> bool {
		let mut Builder = Handle.dialog().message(&Message).kind(Kind);

		if !Title.is_empty() {
			Builder = Builder.title(&Title);
		}

		match Detail.as_deref() {
			Some(DetailText) => {
				// MessageDialogBuilder has no .body() method. Append the detail
				// text to the message so it appears in the dialog body rather
				// than overwriting the title (the original bug).
				let Combined = format!("{}\n\n{}", &Message, DetailText);

				Builder = Handle.dialog().message(&Combined).kind(Kind);

				if !Title.is_empty() {
					Builder = Builder.title(&Title);
				}
			},

			None => {},
		}

		Builder.blocking_show()
	})
	.await
	{
		Ok(Answered) => Ok(json!({ "response": if Answered { 0 } else { 1 } })),

		Err(Error) => Err(format!("showMessageBox join error: {}", Error)),
	}
}
