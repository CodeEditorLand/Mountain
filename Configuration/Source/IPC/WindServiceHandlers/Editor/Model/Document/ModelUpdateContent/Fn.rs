//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Document::ModelUpdateContent::Fn::Fn: replace an open model's content

/// Replaces an open model's content and returns its updated snapshot.
///
/// # Errors
///
/// Returns an error string when the URI or content argument is missing or not
/// a string, or when the model is not open.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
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

	let mut UpdateDocument = |_: &str, Document: &mut DocumentStateDTO| {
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
	};

	#[cfg(not(feature = "ReactorDocuments"))]
	let Updated = RunTime
		.Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.update(URI.as_str(), |Key: &String, Document| {
			UpdateDocument(Key.as_str(), Document)
		});

	#[cfg(feature = "ReactorDocuments")]
	let Updated = RunTime
		.Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.update(URI.as_str(), UpdateDocument)
		.await;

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
	// Under `ReactorBestEffort` the notification is submitted synchronously to
	// the bounded best-effort proactor through `ReactorNotify::Notify`
	// (non-accepted outcomes logged with their bounded detail and kind); with
	// the feature off the original spawned awaited `SendNotification::Fn` call
	// is preserved.
	let URIForCocoon = URI.clone();

	let ContentForCocoon = NewContent.clone();

	#[cfg(feature = "ReactorBestEffort")]
	crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
		"cocoon-main",
		"$acceptModelChanged",
		serde_json::json!([
			{ "$mid": 1, "external": URIForCocoon },

			ContentReplacedEventData(&ContentForCocoon, NewVersion, IsDirty)
		]),
	);

	#[cfg(not(feature = "ReactorBestEffort"))]
	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			let _ = Vine::Client::Dispatch::SendNotification::Fn(
				"cocoon-main".to_string(),
				"$acceptModelChanged".to_string(),
				serde_json::json!([
					{ "$mid": 1, "external": URIForCocoon },

					ContentReplacedEventData(&ContentForCocoon, NewVersion, IsDirty)
				]),
			)
			.await;
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	Ok(json!({
		"content": NewContent,
		"languageId": LanguageID,
		"uri": URI,
		"version": NewVersion,
	}))
}

use std::sync::Arc;

use serde_json::{Value, json};

use super::ContentReplacedEventData::Fn as ContentReplacedEventData;
use crate::{
	ApplicationState::DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
