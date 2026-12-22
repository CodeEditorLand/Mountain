//! # LibraryMountain::Environment::DocumentProvider: document provider facade
//!
//! ## Contract
//!
//! - `Document::Provider::Trait` for `MountainEnvironment`: the impl delegates
//!   `OpenDocument`, `SaveDocument`, `SaveDocumentAs`, `SaveAllDocuments` and
//!   `ApplyDocumentChanges` to private `OpenDocument`, `SaveOperations` and
//!   `ApplyChanges`; `Notifications` sends the Cocoon lifecycle notifications.
//! - `MUST` propagate helper errors as `Common::Enum`.
//!
//! ## Limits
//!
//! - Nothing at this level: each child owns its document operation.
//!
//! Cohesive mechanism: the Document::Provider::Trait impl delegates to the
//! child modules; splitting the impl would separate one provider surface.

use Common::{Document, Document::Provider::Trait as _};

use async_trait::async_trait;

/// Opens documents and resolves content.
mod OpenDocument;

/// Saves single and all documents.
mod SaveOperations;

/// Applies document content changes.
mod ApplyChanges;

/// Sends document model lifecycle notifications to Cocoon.
mod Notifications;

#[async_trait]
impl Document::Provider::Trait
	for crate::Environment::MountainEnvironment::MountainEnvironment
{

	/// Opens a document and returns its URI.
	async fn OpenDocument(
		&self,

		URIComponentsDTO:serde_json::Value,

		LanguageIdentifier:Option<String>,

		Content:Option<String>,
	) -> Result<url::Url, Common::Error::Common::Enum> {
		OpenDocument::OpenDocument(
			self,

			URIComponentsDTO,

			LanguageIdentifier,

			Content,
		)
		.await
	}

	/// Saves the document at `URI`.
	async fn SaveDocument(
		&self,

		URI:url::Url,
	) -> Result<bool, Common::Error::Common::Enum> {
		SaveOperations::SaveDocument(self, URI).await
	}

	/// Saves the document at `OriginalURI` to a new location.
	async fn SaveDocumentAs(
		&self,

		OriginalURI:url::Url,

		NewTargetURI:Option<url::Url>,
	) -> Result<Option<url::Url>, Common::Error::Common::Enum> {
		SaveOperations::SaveDocumentAs(self, OriginalURI, NewTargetURI).await
	}

	/// Saves every dirty document, optionally including non-file documents.
	async fn SaveAllDocuments(
		&self,

		IncludeUntitled:bool,
	) -> Result<Vec<bool>, Common::Error::Common::Enum> {
		SaveOperations::SaveAllDocuments(self, IncludeUntitled).await
	}

	/// Applies content changes to the document at `URI`.
	async fn ApplyDocumentChanges(
		&self,

		URI:url::Url,

		NewVersionIdentifier:i64,

		ChangesDTOCollection:serde_json::Value,

		_IsDirtyAfterChange:bool,

		_IsUndoing:bool,

		_IsRedoing:bool,
	) -> Result<(), Common::Error::Common::Enum> {
		ApplyChanges::ApplyDocumentChanges(
			self,

			URI,

			NewVersionIdentifier,

			ChangesDTOCollection,

			_IsDirtyAfterChange,

			_IsUndoing,

			_IsRedoing,
		)
		.await
	}
}
