//! # LibraryMountain::Environment::Workspace::DocumentProvider::DocumentMetadata::RevertDocument: reloads the open `file://` document at `URI` from disk, clears its dirty flag and notifies Cocoon of the full-content change

impl crate::Environment::MountainEnvironment::MountainEnvironment {
	/// Reloads the open `file://` document at `URI` from disk, clears its dirty
	/// flag and notifies Cocoon via a full-content `$acceptModelChanged` and
	/// `$acceptDirtyStateChanged`.
	///
	/// # Errors
	///
	/// Returns `Common::ErrorCommon` when the URI is not a file URI, the
	/// document is not open or the file cannot be read as UTF-8.
	pub(crate) async fn RevertDocument(
		&self,

		URI: &url::Url,
	) -> Result<bool, Common::Error::Common::ErrorCommon> {
		Metadata::RevertDocument::Fn(self, URI).await
	}
}

use Common::{Document, Document::Provider::DocumentProviderTrait as _};
use async_trait::async_trait;

use super::super::Metadata;
