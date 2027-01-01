//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Document::ModelOpen: open a text model from disk
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `model:open`; reads the file from disk, resolves the language id with the
//!   shared `State::LanguageIDForPath::Fn` resolver (scanned extension
//!   `contributes.languages` associations, then the built-in VS Code tables),
//!   increments or starts the version, registers a `DocumentStateDTO` in
//!   `Documents`, sets the active document URI, notifies Cocoon
//!   `window.didChangeActiveTextEditor`, and returns `{ uri, content, version,
//!   languageId }`.
//! - Sets `IsReadonly` from the on-disk read-only permission bit (a failed stat
//!   is treated as writable).
//! - `MUST` strip a literal `file://` prefix for the disk read and use the
//!   original URI as the document key.
//! - Refuses a missing URI by returning `"model:open requires uri"` and a read
//!   failure by returning `"model:open read failed for ..."` (mechanism:
//!   `M!`/`Require` and `Result`).
//! - Refuses to register a URI that `url::Url::parse` rejects, while still
//!   setting the active URI, notifying Cocoon and returning the content
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not wait for the Cocoon notification and ignores its error. Under
//!   `ReactorBestEffort` the notification is submitted to the bounded
//!   best-effort proactor through `Shared::Utilities::ReactorNotify::Notify`
//!   (non-accepted outcomes logged with their bounded detail and kind); with
//!   the feature off the original spawned awaited `SendNotification::Fn` call
//!   is preserved.
//! - Stored `Lines` and `EOL` come from the shared
//!   `ApplicationState::Internal::TextProcessing::Fn` owner (upstream
//!   `PieceTreeTextBufferBuilder` majority EOL selection and mixed-ending
//!   normalisation), so a trailing newline is represented as a trailing empty
//!   line; the returned `content` is the verbatim file read.
//! - Language association is path-based only (`contributes.languages[].
//!   filenames`/`.extensions` from the scanned extension snapshot); content
//!   shebangs, `filenamePatterns` globs and user `files.associations` are not
//!   consulted. Unknown paths fall back to `plaintext`.

/// Opens a text model from disk and returns its snapshot.
///
/// # Errors
///
/// Returns an error string when the URI argument is missing or not a string,
/// or when the file cannot be read.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let URI = M!(
		Arguments
			|> First
			|> Texted
			|> Require("model:open requires uri")
	)?
	.to_owned();

	// Decode a `file://` URI into a native path (percent escapes and the
	// Windows `/C:/...` drive form); a bare path passes through unchanged.
	let FilePath =
		crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&URI)
			.to_string_lossy()
			.into_owned();

	let Content =
		tokio::fs::read_to_string(&FilePath).await.map_err(|Error| {
			format!("model:open read failed for {}: {}", FilePath, Error)
		})?;

	let LanguageID =
		crate::Environment::Language::LanguageFeatureProvider::State::LanguageIDForPath::Fn(
			&RunTime.Environment.ApplicationState.Extension.ScannedExtensions,

			std::path::Path::new(&FilePath),
		);

	let Version = RunTime
		.Environment
		.ApplicationState
		.Feature
		.Documents
		.Get(&URI)
		.map(|D| D.Version + 1)
		.unwrap_or(1);

	// The initial read-only flag follows the on-disk permission bit; a file
	// that cannot be stat'ed is treated as writable (matching Create).
	let IsReadonly = tokio::fs::metadata(&FilePath)
		.await
		.map(|Meta| Meta.permissions().readonly())
		.unwrap_or(false);

	match url::Url::parse(&URI) {
		Ok(ParsedURI) => {
			let (Lines, EOL) = AnalyzeTextLinesAndEOL(&Content);

			let Document = DocumentStateDTO {
				EOL,

				Encoding: "utf-8".to_owned(),

				IsDirty: false,

				IsReadonly,

				LanguageIdentifier: LanguageID.clone(),

				Lines,

				URI: ParsedURI,

				Version,

				VersionIdentifier: Version,
			};

			#[cfg(not(feature = "ReactorDocuments"))]
			RunTime
				.Environment
				.ApplicationState
				.Feature
				.Documents
				.AddOrUpdate(URI.clone(), Document);

			#[cfg(feature = "ReactorDocuments")]
			RunTime
				.Environment
				.ApplicationState
				.Feature
				.Documents
				.AddOrUpdate(URI.clone(), Document)
				.await;
		},

		Err(_) => {},
	}

	// Track the active document so `nativeHost:getWindows` and the Cocoon
	// `vscode.window.activeTextEditor` shim stay in sync.
	#[cfg(not(feature = "ReactorWorkspaceState"))]
	RunTime
		.Environment
		.ApplicationState
		.Workspace
		.SetActiveDocumentURI(Some(URI.clone()));

	#[cfg(feature = "ReactorWorkspaceState")]
	RunTime
		.Environment
		.ApplicationState
		.Workspace
		.SetActiveDocumentURI(Some(URI.clone()))
		.await;

	// Fire-and-forget: notify Cocoon so its `window.activeTextEditor` shim
	// updates. The notification is cheap (~gRPC framing + 1 JSON field); if
	// Cocoon isn't connected yet the notification error is swallowed. Under
	// `ReactorBestEffort` it is submitted synchronously to the bounded
	// best-effort proactor through `ReactorNotify::Notify` (accepted outcomes
	// are silent, any other outcome is logged with its bounded detail and
	// kind); with the feature off the original spawned awaited
	// `SendNotification::Fn` call is preserved.
	let NotifyURI = URI.clone();

	let NotifyLang = LanguageID.clone();

	#[cfg(feature = "ReactorBestEffort")]
	crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
		"cocoon-main",
		"window.didChangeActiveTextEditor",
		serde_json::json!({ "languageId": NotifyLang, "uri": NotifyURI, "version": Version }),
	);

	#[cfg(not(feature = "ReactorBestEffort"))]
	Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
		let _ = Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),

			"window.didChangeActiveTextEditor".to_string(),

			serde_json::json!({ "languageId": NotifyLang, "uri": NotifyURI, "version": Version }),
		)
		.await;
	}).expect("Hosted::Execution spawn requires a Tokio runtime");

	Ok(json!({
		"content": Content,
		"languageId": LanguageID,
		"uri": URI,
		"version": Version,
	}))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	ApplicationState::{
		DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO,
		Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
