//! # Mountain::IPC::WindServiceHandlers::NativeHost::ShowMessageBox
//!
//! ## What this is
//!
//! Wire method `nativeHost:showMessageBox`: surfaces a blocking modal message
//! dialog via `tauri_plugin_dialog` (`warning`/`warn`, `error`, else info;
//! detail appended to the message body) and returns `{response: 0}` for OK or
//! `{response: 1}` when dismissed.
//!
//! ## What it refuses
//!
//! - Join failures: `"showMessageBox join error: …"`.

use serde_json::{Value, json};
use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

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

	let Joined = tokio::task::spawn_blocking(move || -> bool {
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
	.await;

	match Joined {
		Ok(Answered) => Ok(json!({ "response": if Answered { 0 } else { 1 } })),

		Err(Error) => Err(format!("showMessageBox join error: {}", Error)),
	}
}
