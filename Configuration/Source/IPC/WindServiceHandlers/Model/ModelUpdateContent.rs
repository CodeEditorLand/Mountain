//! # Mountain::IPC::WindServiceHandlers::Model::ModelUpdateContent: replace an open model's content
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `model:updateContent`; replaces an open model's content, increments
//!   `Version`, recomputes `Lines`, sets `IsDirty = true`, notifies Cocoon
//!   `$acceptModelChanged` with `ContentReplacedEventData`, and returns `{ uri,
//!   content, version, languageId }`.
//! - `ContentReplacedEventData(<Content>, <Version>, <IsDirty>) -> Value`:
//!   builds the `$acceptModelChanged` body carrying the supplied dirty flag.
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

	let Updated = RunTime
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
		});

	let (NewVersion, LanguageID, IsDirty) = match Updated {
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

	let VersionForCocoon = NewVersion;

	let IsDirtyForCocoon = IsDirty;

	tokio::spawn(async move {
		let _ = crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),

			"$acceptModelChanged".to_string(),

			serde_json::json!([
				{ "$mid": 1, "external": URIForCocoon },

				ContentReplacedEventData(&ContentForCocoon, VersionForCocoon, IsDirtyForCocoon)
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
		let Uri = Url::parse("file:///tmp/content-replace.rs").expect("uri");

		let mut Document =
			DocumentStateDTO::Create(Uri, None, "let A = 1;\n".to_string())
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

		let Dirty = ContentReplacedEventData(
			"let A = 2;\n",
			Document.Version,
			Document.IsDirty,
		);

		assert_eq!(Dirty["isDirty"], json!(true));
	}
}
