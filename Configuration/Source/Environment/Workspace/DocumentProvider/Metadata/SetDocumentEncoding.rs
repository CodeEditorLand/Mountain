//! # LibraryMountain::Environment::Workspace::DocumentProvider::Metadata::SetDocumentEncoding: updates the encoding of the open document at `URI` and notifies Cocoon via `$acceptEncodingChanged`

/// Updates the encoding of the open document at `URI` and notifies Cocoon via
/// `$acceptEncodingChanged`.
///
/// # Errors
///
/// Returns `Common::ErrorCommon` when the document is not open or `Encoding` is
/// empty.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	uri: &Url,

	encoding: &str,
) -> Result<bool, Error_Common::ErrorCommon> {
	dev_log!(
		"model",
		"[DocumentProvider] Setting encoding={} for: {}",
		encoding,
		uri
	);

	if encoding.is_empty() {
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "Encoding".into(),
			Reason: "Encoding must not be empty".into(),
		});
	}

	let mut Changed = false;

	let mut UpdateDocument = |_: &str, Document: &mut DocumentStateDTO| {
		Changed = Document.Encoding != encoding;

		Document.Encoding = encoding.to_string();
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

	if Changed {
		super::Notifications::NotifyEncodingChanged::Fn(
			Environment,
			uri,
			encoding,
		)
		.await;
	}

	Ok(Changed)
}

use Common::Error::Common as Error_Common;
use url::Url;

use crate::{
	ApplicationState::DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO,
	dev_log,
};
