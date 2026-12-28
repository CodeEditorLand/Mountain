//! # LibraryMountain::Environment::Workspace::DocumentProvider::DocumentMetadata::SetDocumentEncoding: leaf

impl crate::Environment::MountainEnvironment::MountainEnvironment {

	/// Updates the encoding of the open document at `URI` and notifies Cocoon
	/// via `$acceptEncodingChanged`.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the document is not open or `Encoding` is
	/// empty.
	pub(crate) async fn SetDocumentEncoding(
		&self,

		URI:&url::Url,

		Encoding:&str,
	) -> Result<bool, Common::Error::Common::Enum> {
		Metadata::SetDocumentEncoding::Fn(self, URI, Encoding).await
	}
}

use Common::{Document, Document::Provider::Trait as _};

use async_trait::async_trait;

use super::super::Metadata;
