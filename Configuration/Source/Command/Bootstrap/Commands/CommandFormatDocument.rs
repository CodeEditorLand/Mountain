//! # LibraryMountain::Command::Bootstrap::Commands::CommandFormatDocument: format-document command
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Window, RunTime, Argument) -> Pin<Box<dyn
//!   Future<Output = Result<Value, String>> + Send>>`: reads the active
//!   document URI, asks the language-feature registry for formatting edits and
//!   applies them through `Workspace::ApplyEdit`.
//! - Refuses a missing active document URI with `"No active document URI found
//!   in state"` and an invalid URI with `"Invalid URI in window state"`
//!   (mechanism: `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - Uses fixed formatting options (`insertSpaces: true`, `tabSize: 4`).
//! - Returns an acknowledgement when there is no provider or no edit.

/// A native command that orchestrates the "Format Document" action.
pub(in crate::Command::Bootstrap) fn Fn(
	_ApplicationHandle:AppHandle<Wry>,

	_Window:WebviewWindow<Wry>,

	RunTime:Arc<ApplicationRunTime>,

	_Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {

	Box::pin(async move {
		dev_log!("commands", "[Native Command] Executing Format Document...");

		let URIString = (&RunTime.Environment.ApplicationState)
			.Workspace
			.GetActiveDocumentURI()
			.clone()
			.ok_or("No active document URI found in state".to_string())?;

		let URI = Url::parse(&URIString)
			.map_err(|_| "Invalid URI in window state".to_string())?;

		// Example formatting options
		let Options = json!({ "insertSpaces": true, "tabSize": 4 });

		// 1. Get the formatting edits from the language feature provider.

		match {
			let Eliminated:Arc<dyn Registry::Trait> =
				RunTime.Environment.Require();

			Eliminated
		}
		.ProvideDocumentFormattingEdits(URI.clone(), Options)
		.await
		.map_err(|Error| Error.to_string())?
		{
			Some(Edits) => {
				if Edits.is_empty() {
					dev_log!(
						"commands",

						"[Native Command] No formatting changes to apply."
					);

					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::Struct::New(
							"Command:Bootstrap",
						),
					);
				}

				// 2. Convert the text edits into a WorkspaceEdit.

				// 3. Apply the workspace edit.
				dev_log!(
					"commands",

					"[Native Command] Applying formatting edits..."
				);

				RunTime
					.Run(ApplyEdit::Fn(Struct {
						Edits:vec![(
							serde_json::to_value(&URI)
								.map_err(|Error| Error.to_string())?,

							Edits
								.into_iter()
								.map(serde_json::to_value)
								.collect::<Result<Vec<_>, _>>()
								.map_err(|Error| Error.to_string())?,
						)],
					}))
					.await
					.map_err(|Error| Error.to_string())?;
			},

			None => {
				dev_log!(
					"commands",

					"[Native Command] No formatting provider found for this \
					 document."
				);
			},
		}

		Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::Struct::New(
				"Command:Bootstrap",
			),
		)
	})
}

use std::{future::Future, pin::Pin, sync::Arc};

use Common::{
	DTO::Struct,
	Effect::RunTime::Trait as _,
	Environment::Requires::Trait as _,
	LanguageFeature::Registry,
	Workspace::ApplyEdit,
};

use serde_json::{Value, json};

use tauri::{AppHandle, WebviewWindow, Wry};

use url::Url;

use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
