//! # Mountain::IPC::WindServiceHandlers::Model::TextfileWrite
//!
//! ## What this is
//!
//! Wire method `textFile:write`: writes text to disk without touching the
//! document registry, then fires `$acceptModelSaved` to Cocoon from a spawned
//! task so extensions receive `onDidSaveTextDocument`.
//!
//! ## What it refuses
//!
//! - Missing path: `"textFile:write requires path as first argument"`; write
//!   failures: `"textFile:write failed: …"`; notification failures are logged.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

pub async fn Fn(
	_runtime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Path = M!(
		Arguments
			|> First
			|> Texted
			|> Require("textFile:write requires path as first argument")
	)?
	.to_string();

	let Content = M!(Arguments |> Key(1) |> Texted |> Or("") |> Genic);

	tokio::fs::write(&Path, Content.as_bytes())
		.await
		.map_err(|Error| format!("textFile:write failed: {}", Error))?;

	dev_log!("vfs", "textFile:write ok path={} bytes={}", Path, Content.len());

	// T1.4 - notify Cocoon that the model on disk now matches the editor
	// buffer, firing `onDidSaveTextDocument` for all subscribed extensions
	// (format-on-save, organize-imports, save listeners, etc.).
	// Fire-and-forget: the write is already complete; a Vine failure here
	// must not cause the save IPC call to fail from the workbench's
	// perspective.
	let FileURI = format!("file://{}", Path);

	tokio::spawn(async move {
		match crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),
			"$acceptModelSaved".to_string(),
			json!({ "uri": FileURI }),
		)
		.await
		{
			Err(Error) => {
				dev_log!(
					"vfs",
					"warn: [TextfileWrite] $acceptModelSaved notify failed: \
					 {:?}",
					Error
				);
			},

			Ok(_) => {},
		}
	});

	Ok(Value::Null)
}
