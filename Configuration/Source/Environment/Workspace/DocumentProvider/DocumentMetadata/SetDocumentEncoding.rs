//! # LibraryMountain::Environment::Workspace::DocumentProvider::DocumentMetadata::SetDocumentEncoding: updates the encoding of the open document at `URI` and notifies Cocoon via `$acceptEncodingChanged`

impl crate::Environment::MountainEnvironment::MountainEnvironment {
	/// Updates the encoding of the open document at `URI` and notifies Cocoon
	/// via `$acceptEncodingChanged`.
	///
	/// # Errors
	///
	/// Returns `Common::ErrorCommon` when the document is not open or
	/// `Encoding` is empty.
	pub(crate) async fn SetDocumentEncoding(
		&self,

		URI: &url::Url,

		Encoding: &str,
	) -> Result<bool, Common::Error::Common::ErrorCommon> {
		Metadata::SetDocumentEncoding::Fn(self, URI, Encoding).await
	}
}

use Common::{Document, Document::Provider::DocumentProviderTrait as _};
use async_trait::async_trait;

use super::super::Metadata;
