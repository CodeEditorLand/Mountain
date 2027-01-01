//! # LibraryMountain::Environment::Workspace::DocumentProvider::DocumentMetadata::SetDocumentReadonly: leaf

impl crate::Environment::MountainEnvironment::MountainEnvironment {
	/// Updates the read-only flag of the open document at `URI` and notifies
	/// Cocoon via `$acceptReadonlyStateChanged`.
	///
	/// # Errors
	///
	/// Returns `Common::ErrorCommon` when the document is not open.
	pub(crate) async fn SetDocumentReadonly(
		&self,

		URI: &url::Url,

		IsReadonly: bool,
	) -> Result<bool, Common::Error::Common::ErrorCommon> {
		Metadata::SetDocumentReadonly::Fn(self, URI, IsReadonly).await
	}
}

use Common::{Document, Document::Provider::DocumentProviderTrait as _};
use async_trait::async_trait;

use super::super::Metadata;
