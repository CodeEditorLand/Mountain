//! # LibraryMountain::IPC::WindServiceHandlers::Model::ModelUpdateContent: replace an open model's content
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `model:updateContent`; replaces an open model's content, increments
//!   `Version`, recomputes `Lines`, sets `IsDirty = true`, notifies Cocoon
//!   `$acceptModelChanged` with `ContentReplacedEventData`, and returns `{ uri,
//!   content, version, languageId }`.
//! - `ContentReplacedEventData(<Content>, <Version>, <IsDirty>) -> Value`:
//!   builds the `$acceptModelChanged` body for a full-content replace.
//! - `ContentDeltaEventData(<Changes>, <Version>, <IsDirty>) -> Value`: builds
//!   the `$acceptModelChanged` body for an incremental delta (changes
//!   populated, no full `content`).
//! - Refuses a missing or non-string URI/content by returning
//!   `"model:updateContent requires ..."` and a model that is not open by
//!   returning `"model:updateContent - model not open: ..."` (mechanism:
//!   `M!`/`Require` and `Option`).
//!
//! ## Limits
//!
//! - Does not wait for the Cocoon notification and ignores its error.
//! - Always marks the stored document dirty; the dirty flag passed to Cocoon is
//!   the stored flag after that mutation.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

/// Builds the `$acceptModelChanged` body for a full-content replace.
///
/// `IsDirty` is the stored document's flag, never a literal: a document
/// that is clean again (an undo back to the saved state) has to reach
/// Cocoon as clean, or every `document.isDirty` read in an extension
/// reports the wrong state.
pub(crate) fn ContentReplacedEventData(
	Content:&str,

	Version:i64,

	IsDirty:bool,
) -> Value {

	json!({
		"changes": [],
		"content": Content,
		"isDirty": IsDirty,
		"versionId": Version,
	})
}

/// Builds the `$acceptModelChanged` body for an incremental delta.
///
/// The change list is forwarded as 1-based Monaco ranges; `content` is
/// deliberately absent so Cocoon applies the edits against its own copy
/// instead of replacing the whole document.
pub(crate) fn ContentDeltaEventData(
	Changes:Value,

	Version:i64,

	IsDirty:bool,
) -> Value {

	json!({
		"changes": Changes,
		"isDirty": IsDirty,
		"versionId": Version,
	})
}

/// Replaces an open model's content and returns its updated snapshot.
///
/// # Errors
///
/// Returns an error string when the URI or content argument is missing or not
/// a string, or when the model is not open.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let URI = M!(
		Arguments
			|> First
			|> Texted
			|> Require("model:updateContent requires uri")
	)?
	.to_owned();

	let NewContent = M!(
		Arguments
			|> Key(1)
			|> Texted
			|> Require("model:updateContent requires content")
	)?
	.to_owned();

	let (NewVersion, LanguageID, IsDirty) = match RunTime
		.Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.update(URI.as_str(), |_, Document| {
			Document.Version += 1;

			// Reuse the existing line vector's capacity.
			Document.Lines.clear();

			Document.Lines.extend(NewContent.lines().map(str::to_owned));

			Document.IsDirty = true;

			(
				Document.Version,

				Document.LanguageIdentifier.clone(),

				Document.IsDirty,
			)
		}) {
		None => {
			return Err(format!(
				"model:updateContent - model not open: {}",

				URI
			));
		},

		Some(Triple) => Triple,
	};

	// Notify Cocoon so `onDidChangeTextDocument` fires with the new content.
	let URIForCocoon = URI.clone();

	let ContentForCocoon = NewContent.clone();

	tokio::spawn(async move {
		let _ = crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),

			"$acceptModelChanged".to_string(),

			serde_json::json!([
				{ "$mid": 1, "external": URIForCocoon },

				ContentReplacedEventData(&ContentForCocoon, NewVersion, IsDirty)
			]),
		)
		.await;
	});

	Ok(json!({
		"content": NewContent,
		"languageId": LanguageID,
		"uri": URI,
		"version": NewVersion,
	}))
}

#[cfg(test)]
/// Tests that prove the content-replace event reports the supplied dirty flag.
mod Test {
	use url::Url;

	use super::*;

	use crate::ApplicationState::DTO::DocumentStateDTO::DocumentStateDTO;

	/// A content replace reports the supplied dirty flag rather than a literal.
	#[test]
	fn content_replaced_event_carries_the_document_dirty_state() {
		let mut Document = DocumentStateDTO::Create(
			Url::parse("file:///tmp/content-replace.rs").expect("uri"),

			None,

			"let A = 1;\n".to_string(),
		)
		.expect("document");

		assert!(!Document.IsDirty, "a freshly created document is clean");

		let Clean = ContentReplacedEventData(
			"let A = 1;\n",

			Document.Version,

			Document.IsDirty,
		);

		assert_eq!(Clean["isDirty"], json!(false));

		assert_eq!(Clean["content"], json!("let A = 1;\n"));

		assert_eq!(Clean["versionId"], json!(Document.Version));

		Document.IsDirty = true;

		assert_eq!(
			ContentReplacedEventData(
				"let A = 2;\n",

				Document.Version,

				Document.IsDirty,
			)["isDirty"],

			json!(true)
		);
	}

	/// A delta event carries the 1-based changes and omits full `content`.
	#[test]
	fn content_delta_event_carries_changes_without_content() {
		let Changes = json!([{
			"range": {
				"endColumn": 1,
				"endLineNumber": 1,
				"startColumn": 1,
				"startLineNumber": 1
			},
			"rangeLength": 0,
			"rangeOffset": 0,
			"text": "let B = 2;\n"
		}]);

		let Event = ContentDeltaEventData(Changes.clone(), 7, true);

		assert_eq!(Event["changes"], Changes);

		assert!(Event.get("content").is_none());

		assert_eq!(Event["versionId"], json!(7));

		assert_eq!(Event["isDirty"], json!(true));
	}
}
