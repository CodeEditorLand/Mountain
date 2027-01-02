//! # LibraryMountain::Environment::Workspace::DocumentProvider::Metadata::SetDocumentReadonly: updates the read-only flag of the open document at `URI` and notifies Cocoon via `$acceptReadonlyStateChanged`

/// Updates the read-only flag of the open document at `URI` and notifies
/// Cocoon via `$acceptReadonlyStateChanged`.
///
/// # Errors
///
/// Returns `Common::ErrorCommon` when the document is not open.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	uri: &Url,

	is_readonly: bool,
) -> Result<bool, Error_Common::ErrorCommon> {
	dev_log!(
		"model",
		"[DocumentProvider] Setting readonly={} for: {}",
		is_readonly,
		uri
	);

	let mut Changed = false;

	let mut UpdateDocument = |_: &str, Document: &mut DocumentStateDTO| {
		Changed = Document.IsReadonly != is_readonly;

		Document.IsReadonly = is_readonly;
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
		super::Notifications::NotifyReadonlyStateChanged::Fn(
			Environment,
			uri,
			is_readonly,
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
