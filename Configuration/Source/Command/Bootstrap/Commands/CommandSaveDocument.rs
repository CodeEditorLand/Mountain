//! # LibraryMountain::Command::Bootstrap::Commands::CommandSaveDocument: save-document command
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Window, RunTime, Argument) -> Pin<Box<dyn
//!   Future<Output = Result<Value, String>> + Send>>`: mirrors the
//!   `Workspace.Save` Track effect: fires `document.willSave` at Cocoon
//!   (bounded at 1500 ms), round-trips the save through Sky's
//!   `sky://workspace/save` request (the editor owns the dirty model), then
//!   notifies `$acceptModelSaved` so `onDidSaveTextDocument` fires.
//! - An explicit URI in the argument wins over the active-document state; a Sky
//!   error falls back to the input URI.
//! - Refuses a missing active document URI with `"No active document URI found
//!   in state"` (mechanism: `ok_or`).
//!
//! ## Limits
//!
//! - Ignores notification and save errors after logging (best effort); the 1500
//!   ms `document.willSave` timeout and `$acceptModelSaved` send failures are
//!   logged as warnings.

/// A native command for saving the current document.
///
/// Mirrors the `Workspace.Save` Track effect: fires `document.willSave` at
/// Cocoon (bounded at 1500 ms), round-trips the save through Sky's
/// `sky://workspace/save` request (the editor owns the dirty model), then
/// notifies `$acceptModelSaved` so `onDidSaveTextDocument` fires. An explicit
/// URI in the argument wins over the active-document state; a Sky error
/// falls back to the input URI.
pub(in crate::Command::Bootstrap) fn Fn(
	_ApplicationHandle:AppHandle<Wry>,

	_Window:WebviewWindow<Wry>,

	RunTime:Arc<ApplicationRunTime>,

	Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {

	Box::pin(async move {
		Hosted::Diagnostic_Verbose!(
			Hosted::Diagnostic::Code::MountainCommandProgress,

			"[Native Command] Executing Save Document...";
			"command" => "workspace.save",

			"stage" => "start"
		);

		let ArgumentURI = match &Argument {
			Value::String(S) if !S.is_empty() => Some(S.clone()),
			Value::Array(Item) => {
				M!(Item |> First |> Texted |> Map(str::to_owned))
			},
			Value::Object(Object) => {
				M!(Object
					|> Key("external")
					|> Texted
					|> Map(str::to_owned)
					|> Or_Else(|| M!(Object
						|> Key("uri")
						|> Texted
						|> Map(str::to_owned))))
			},
			_ => None,
		};

		let URIVal = json!(M!(Take_Some_Or(ArgumentURI, URI, {
			RunTime
				.Environment
				.ApplicationState
				.Workspace
				.GetActiveDocumentURI()
				.clone()
				.ok_or("No active document URI found in state".to_string())?
		})));

		// Classify the saved URI against Mountain's open notebook documents so
		// Cocoon's `document.willSave` route reaches the upstream
		// `ExtHostNotebookDocumentSaveParticipant` for notebooks and
		// `ExtHostDocumentSaveParticipant` for text documents.
		let NotebookKey = crate::Track::Effect::CreateEffectForRequest::MainThread::Utilities::KeyText::Fn(&URIVal);

		let IsNotebook = !NotebookKey.is_empty()

			&& RunTime
				.Environment
				.ApplicationState
				.Feature
				.MainThread
				.Notebooks
				.Documents
				.Get(&NotebookKey)
				.is_some();

		// Give extensions their onWillSaveTextDocument window, bounded so a
		// hung extension host can't block the user's save gesture.
		match tokio::time::timeout(
			std::time::Duration::from_millis(1500),

			Vine::Client::Dispatch::SendNotification::Fn(
				"cocoon-main".to_string(),

				"document.willSave".to_string(),

				json!({ "notebook": IsNotebook, "reason": 1, "uri": URIVal }),
			),
		)
		.await
		{
			Err(_) => {
				Hosted::Diagnostic_Log!(
					Hosted::Diagnostic::Code::MountainCommandSaveDocumentWillSaveFailed,

					"[Save Document] document.willSave timed out after 1500 ms";
					"command" => "workspace.save",

					"outcome" => "timeout",

					"stage" => "document.willSave",

					"timeoutMs" => 1500usize
				);
			},

			Ok(Err(Error)) => {
				Hosted::Diagnostic_Log!(
					Hosted::Diagnostic::Code::MountainCommandSaveDocumentWillSaveFailed,

					"[Save Document] document.willSave failed: {}",

					Error;
					"command" => "workspace.save",

					"error" => Error,

					"outcome" => "error",

					"stage" => "document.willSave"
				);
			},

			Ok(Ok(())) => {},
		}

		let SaveResult = match crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
			&RunTime.Environment,

			"sky://workspace/save",

			URIVal.clone(),
		)
		.await
		{
			Ok(Result) => {
				if Result.is_null() {
					URIVal.clone()
				} else {
					Result
				}
			},
			Err(Error) => {
				Hosted::Diagnostic_Log!(
					Hosted::Diagnostic::Code::MountainCommandSaveDocumentSaveRequestFailed,

					"[Save Document] Sky did not answer ({:?}); ok",

					Error;
					"command" => "workspace.save",

					"error" => format!("{:?}", Error),

					"request" => "sky://workspace/save"
				);

				URIVal.clone()
			},
		};

		M!(Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),

			"$acceptModelSaved".to_string(),

			json!({ "uri": URIVal }),
		)
		.await |> Best_Effort(|Error| Hosted::Diagnostic_Log!(
				Hosted::Diagnostic::Code::MountainCommandSaveDocumentAcceptModelSavedNotifyFailed,

				"[Save Document] $acceptModelSaved notify failed: {}",

				Error;

				"command" => "workspace.save",

				"error" => Error,

				"notification" => "$acceptModelSaved"
			)));

		Ok(SaveResult)
	})
}

use std::{future::Future, pin::Pin, sync::Arc};

use serde_json::{Value, json};

use tauri::{AppHandle, WebviewWindow, Wry};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
