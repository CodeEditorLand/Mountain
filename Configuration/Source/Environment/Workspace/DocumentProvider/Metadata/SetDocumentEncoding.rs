//! # LibraryMountain::Environment::Workspace::DocumentProvider::Metadata::SetDocumentEncoding: fn

use Common::Error::Common as Error_Common;
use url::Url;

use crate::dev_log;

/// Updates the encoding of the open document at `URI` and notifies Cocoon via
/// `$acceptEncodingChanged`.
///
/// # Errors
///
/// Returns `Common::Enum` when the document is not open or `Encoding` is empty.
pub(in crate::Environment::Workspace::DocumentProvider) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,

	encoding:&str,
) -> Result<bool, Error_Common::Enum> {
	dev_log!(
		"model",
		"[DocumentProvider] Setting encoding={} for: {}",
		encoding,
		uri
	);

	if encoding.is_empty() {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Encoding".into(),
			Reason:"Encoding must not be empty".into(),
		});
	}

	let mut Changed = false;

	let Found = Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.update(uri.as_str(), |_, Document| {
			Changed = Document.Encoding != encoding;

			Document.Encoding = encoding.to_string();
		});

	if Found.is_none() {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"URI".into(),
			Reason:format!("Document is not open: {}", uri),
		});
	}

	if Changed {
		super::Notifications::NotifyEncodingChanged::Fn(Environment, uri, encoding)
			.await;
	}

	Ok(Changed)
}
