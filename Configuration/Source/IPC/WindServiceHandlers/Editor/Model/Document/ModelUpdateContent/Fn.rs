//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Document::ModelUpdateContent::Fn::Fn: replace an open model's content
//!

use std::sync::Arc;

use serde_json::{Value, json};

use super::ContentReplacedEventData::Fn as ContentReplacedEventData;
use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;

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
		let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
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
