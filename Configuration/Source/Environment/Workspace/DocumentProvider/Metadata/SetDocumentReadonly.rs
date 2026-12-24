//! # LibraryMountain::Environment::Workspace::DocumentProvider::Metadata::SetDocumentReadonly: fn

use Common::Error::Common as Error_Common;
use url::Url;

use crate::dev_log;

/// Updates the read-only flag of the open document at `URI` and notifies
/// Cocoon via `$acceptReadonlyStateChanged`.
///
/// # Errors
///
/// Returns `Common::Enum` when the document is not open.
pub(in crate::Environment::Workspace::DocumentProvider) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,

	is_readonly:bool,
) -> Result<bool, Error_Common::Enum> {
	dev_log!(
		"model",
		"[DocumentProvider] Setting readonly={} for: {}",
		is_readonly,
		uri
	);

	let mut Changed = false;

	let Found = Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.update(uri.as_str(), |_, Document| {
			Changed = Document.IsReadonly != is_readonly;

			Document.IsReadonly = is_readonly;
		});

	if Found.is_none() {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"URI".into(),
			Reason:format!("Document is not open: {}", uri),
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
