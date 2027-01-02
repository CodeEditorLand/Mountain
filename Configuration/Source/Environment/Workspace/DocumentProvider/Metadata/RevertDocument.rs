//! # LibraryMountain::Environment::Workspace::DocumentProvider::Metadata::RevertDocument: reloads the open `file://` document at `URI` from disk, clears its dirty flag and notifies Cocoon of the full-content change

/// Reloads the open `file://` document at `URI` from disk, clears its dirty
/// flag and notifies Cocoon via a full-content `$acceptModelChanged` and
/// `$acceptDirtyStateChanged`.
///
/// # Errors
///
/// Returns `Common::ErrorCommon` when the URI is not a file URI, the document
/// is not open or the file cannot be read as UTF-8.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	uri: &Url,
) -> Result<bool, Error_Common::ErrorCommon> {
	dev_log!("model", "[DocumentProvider] Reverting document: {}", uri);

	if uri.scheme() != "file" {
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "URI".into(),
			Reason: "RevertDocument requires a file:// URI".into(),
		});
	}

	let Path = uri.to_file_path().map_err(|_| {
		Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "URI".into(),
			Reason: "Cannot convert file URI to path".into(),
		}
	})?;

	let Content = String::from_utf8(std::fs::read(&Path).map_err(|Error| {
		Error_Common::ErrorCommon::FileSystemIO {
			Description: Error.to_string(),
			Path: Path.clone(),
		}
	})?)
	.map_err(|Error| {
		Error_Common::ErrorCommon::FileSystemIO {
			Description: Error.to_string(),
			Path: Path.clone(),
		}
	})?;

	let (Lines, EOL) = AnalyzeTextLinesAndEOL(&Content);

	let mut Replaced: Option<(i64, String)> = None;

	let mut UpdateDocument = |_: &str, Document: &mut DocumentStateDTO| {
		Document.Lines = Lines.clone();

		Document.EOL = EOL.clone();

		Document.IsDirty = false;

		Document.Version += 1;

		Document.VersionIdentifier += 1;

		Replaced = Some((Document.Version, Content.clone()));
	};

	#[cfg(not(feature = "ReactorDocuments"))]
	let Missing = Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.update(uri.as_str(), |Key: &String, Document| {
			UpdateDocument(Key.as_str(), Document)
		})
		.is_none();

	#[cfg(feature = "ReactorDocuments")]
	let Missing = Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.update(uri.as_str(), UpdateDocument)
		.await
		.is_none();

	if Missing {
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "URI".into(),
			Reason: format!("Document is not open: {}", uri),
		});
	}

	let Some((NewVersion, NewContent)) = Replaced else {
		return Ok(false);
	};

	super::Notifications::NotifyModelContentReplaced::Fn(
		Environment,
		uri,
		NewVersion,
		&NewContent,
		false,
	)
	.await;

	super::Notifications::NotifyDirtyStateChanged::Fn(Environment, uri, false)
		.await;

	Ok(true)
}

use Common::Error::Common as Error_Common;
use url::Url;

use crate::{
	ApplicationState::{
		DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO,
		Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL,
	},
	dev_log,
};
