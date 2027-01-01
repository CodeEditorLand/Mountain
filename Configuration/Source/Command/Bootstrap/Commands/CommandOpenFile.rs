//! # LibraryMountain::Command::Bootstrap::Commands::CommandOpenFile: open-file command
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Window, RunTime, Argument) -> Pin<Box<dyn
//!   Future<Output = Result<Value, String>> + Send>>`: shows the open dialog
//!   through `ShowOpenDialog::Fn(None)` and opens the first selected path
//!   through `Document::Open::Fn`.
//! - Refuses an invalid file path with `"Invalid file path"` (mechanism:
//!   `URL::from_file_path` mapped to `Err`).
//!
//! ## Limits
//!
//! - Opens only the first selected path; cancelling or an empty selection
//!   returns an acknowledgement without opening anything.

/// A native command that orchestrates the "Open File" dialog flow.
pub(in crate::Command::Bootstrap) fn Fn(
	_ApplicationHandle:AppHandle<Wry>,

	_Window:WebviewWindow<Wry>,

	RunTime:Arc<ApplicationRunTime>,

	_Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {

	Box::pin(async move {
		dev_log!("commands", "[Native Command] Executing Open File...");

		match RunTime
			.Run(ShowOpenDialog::Fn(None))
			.await
			.map_err(|Error| Error.to_string())?
		{
			Some(Paths) => {
				match Paths.first() {
					Some(Path) => {
						// We have a path, now open the document.

						RunTime
							.Run(Open::Fn(
								json!({ "external": Url::from_file_path(Path)
							.map_err(|_| "Invalid file path".to_string())?.to_string() }),

								None,

								None,
							))
							.await
							.map_err(|Error| Error.to_string())?;
					},

					None => {},
				}
			},

			None => {},
		}

		Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"Command:Bootstrap",
			),
		)
	})
}

use std::{future::Future, pin::Pin, sync::Arc};

use Common::{
	Document::Open,
	Effect::RunTime::EffectRunTime as _,
	Environment::Requires::EnvironmentRequires as _,
	UserInterface::ShowOpenDialog,
};

use serde_json::{Value, json};

use tauri::{AppHandle, WebviewWindow, Wry};

use url::Url;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
