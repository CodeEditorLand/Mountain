//! Wire method: `nativeHost:showMessageBox`.
//! Surfaces a blocking modal message dialog via `tauri_plugin_dialog`.
//! Returns `{ response: 0 }` (OK pressed) or `{ response: 1 }` (dismissed).
//! VS Code destructures `result.response` to determine which button was chosen.

use FactoryMacro::T;
use serde_json::{Value, json};
use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Options =
		(Arguments).get(0).cloned().unwrap_or(::serde_json::Value::Null);

	let Message = Options
		.get("message")
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	let Detail =
		Options.get("detail").and_then(Value::as_str).map(str::to_string);

	let DialogType = T!(Options
		.get("type")
		.and_then(Value::as_str)
		.map(|S| S.to_lowercase())
		|> Default);

	let Title =
		Options.get("title").and_then(Value::as_str).unwrap_or("").to_string();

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
