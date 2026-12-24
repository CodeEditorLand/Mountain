//! # LibraryMountain::Environment::Workspace::DocumentProvider::Metadata::RevertDocument: fn

use Common::Error::Common as Error_Common;
use url::Url;

use crate::{
	ApplicationState::Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL,
	dev_log,
};

/// Reloads the open `file://` document at `URI` from disk, clears its dirty
/// flag and notifies Cocoon via a full-content `$acceptModelChanged` and
/// `$acceptDirtyStateChanged`.
///
/// # Errors
///
/// Returns `Common::Enum` when the URI is not a file URI, the document is not
/// open or the file cannot be read as UTF-8.
pub(in crate::Environment::Workspace::DocumentProvider) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,
) -> Result<bool, Error_Common::Enum> {
	dev_log!("model", "[DocumentProvider] Reverting document: {}", uri);

	if uri.scheme() != "file" {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"URI".into(),
			Reason:"RevertDocument requires a file:// URI".into(),
		});
	}

	let Path = uri.to_file_path().map_err(|_| {
		Error_Common::Enum::InvalidArgument {
			ArgumentName:"URI".into(),
			Reason:"Cannot convert file URI to path".into(),
		}
	})?;

	let Bytes = std::fs::read(&Path).map_err(|Error| {
		Error_Common::Enum::FileSystemIO {
			Description:Error.to_string(),
			Path:Path.clone(),
		}
	})?;

	let Content = String::from_utf8(Bytes).map_err(|Error| {
		Error_Common::Enum::FileSystemIO {
			Description:Error.to_string(),
			Path:Path.clone(),
		}
	})?;

	let (Lines, EOL) = AnalyzeTextLinesAndEOL(&Content);

	let mut Replaced:Option<(i64, String)> = None;

	let Found = Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.update(uri.as_str(), |_, Document| {
			Document.Lines = Lines.clone();

			Document.EOL = EOL.clone();

			Document.IsDirty = false;

			Document.Version += 1;

			Document.VersionIdentifier += 1;

			Replaced = Some((Document.Version, Content.clone()));
		});

	if Found.is_none() {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"URI".into(),
			Reason:format!("Document is not open: {}", uri),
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
