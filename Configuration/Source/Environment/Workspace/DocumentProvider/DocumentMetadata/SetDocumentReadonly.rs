//! # LibraryMountain::Environment::Workspace::DocumentProvider::DocumentMetadata::SetDocumentReadonly: leaf

use Common::{Document, Document::Provider::Trait as _};
use async_trait::async_trait;

use super::super::Metadata;
impl crate::Environment::MountainEnvironment::MountainEnvironment {
	/// Updates the read-only flag of the open document at `URI` and notifies
	/// Cocoon via `$acceptReadonlyStateChanged`.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the document is not open.
	pub(crate) async fn SetDocumentReadonly(
		&self,

		URI:&url::Url,

		IsReadonly:bool,
	) -> Result<bool, Common::Error::Common::Enum> {
		Metadata::SetDocumentReadonly::Fn(self, URI, IsReadonly).await
	}
}
