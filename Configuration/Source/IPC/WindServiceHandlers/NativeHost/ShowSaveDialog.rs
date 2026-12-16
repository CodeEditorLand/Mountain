//! Wire method: `nativeHost:showSaveDialog`.
//! Returns `{ canceled: bool, filePath?: string }`.

use FactoryMacro::T;
use serde_json::{Value, json};
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Options =
		(Arguments).get(0).cloned().unwrap_or(::serde_json::Value::Null);

	let Title = T!(Texted(Options, "title", "Save")).to_string();

	let DefaultPath = T!(Options
		.get("defaultPath")
		.and_then(|V| V.as_str())
		.map(|S| S.to_string()));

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
