//! Replace an open model's content. Increments `Version`,
//! recomputes `Lines`, marks `IsDirty=true`. Mirrors VS Code's
//! `TextDocument.update(...)` semantics - the Monaco model
//! observers see a single coherent edit, not partial state.
//!
//! Errors when the URI isn't open; callers must `ModelOpen`
//! first.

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
		"content": Content,
		"versionId": Version,
		"isDirty": IsDirty,
		"changes": [],
	})
}

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let URI = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or("model:updateContent requires uri".to_string())?
		.to_owned();

	let NewContent = Arguments
		.get(1)
		.and_then(|V| V.as_str())
		.ok_or("model:updateContent requires content".to_string())?
		.to_owned();

	let (NewVersion, LanguageID, IsDirty) = match RunTime
		.Environment
		.ApplicationState
		.Feature
		.Documents
		.Get(&URI)
	{
		None => {
			return Err(format!(
				"model:updateContent - model not open: {}",
				URI
			));
		},

		Some(mut Document) => {
			Document.Version += 1;

			Document.Lines = NewContent.lines().map(|L| L.to_owned()).collect();

			Document.IsDirty = true;

			let Version = Document.Version;

			let LangID = Document.LanguageIdentifier.clone();

			// The store's record of "differs from disk" is what Cocoon is
			// told; the event carries the document's flag, not a literal.
			let IsDirty = Document.IsDirty;

			RunTime
				.Environment
				.ApplicationState
				.Feature
				.Documents
				.AddOrUpdate(URI.clone(), Document);

			(Version, LangID, IsDirty)
		},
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
				{ "external": URIForCocoon, "$mid": 1 },

				ContentReplacedEventData(&ContentForCocoon, VersionForCocoon, IsDirtyForCocoon)
			]),
		)
		.await;
	});

	Ok(json!({
		"uri": URI,
		"content": NewContent,
		"version": NewVersion,
		"languageId": LanguageID,
	}))
}

#[cfg(test)]
mod Test {

	use url::Url;

	use super::*;
	use crate::ApplicationState::DTO::DocumentStateDTO::DocumentStateDTO;

	/// A content replace must report the document's stored dirty state.
	///
	/// The `$acceptModelChanged` body used to hard-code `isDirty: true`, so
	/// a clean document looked dirty to every extension reading
	/// `document.isDirty` after the workbench pushed its content.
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
