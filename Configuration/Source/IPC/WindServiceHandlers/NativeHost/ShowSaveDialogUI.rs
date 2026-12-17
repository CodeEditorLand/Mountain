//! # Mountain::IPC::WindServiceHandlers::NativeHost::ShowSaveDialogUI
//!
//! ## What this is
//!
//! Wire method `UserInterface.ShowSaveDialog`: blocking native save dialog
//! returning a bare path string or `null` so Wind's `typeof Result === "string"`
//! guard finds a string value directly.
//!
//! ## What it refuses
//!
//! - Join failures: `"UserInterface.ShowSaveDialog join error: …"`.

use serde_json::{Value, json};
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Options = M!(Arguments |> First |> Clone |> Default);

	let Title = M!(Options |> Key("title") |> Texted |> Or("Save") |> Genic);

	let DefaultPath =
		M!(Options |> Key("defaultPath") |> Texted |> Map(str::to_string));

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
		Ok(Some(Path)) => Ok(json!(Path)),

		Ok(None) => Ok(Value::Null),

		Err(Error) => {
			Err(format!("UserInterface.ShowSaveDialog join error: {}", Error))
		},
	}
}
