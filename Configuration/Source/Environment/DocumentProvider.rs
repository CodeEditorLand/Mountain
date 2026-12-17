//! # Mountain::Environment::DocumentProvider
//!
//! ## What this is
//!
//! `Document::Provider::Trait` for `MountainEnvironment`: the single impl block
//! delegates `OpenDocument`, `SaveDocument`, `SaveDocumentAs`,
//! `SaveAllDocuments` and `ApplyDocumentChanges` to private helper modules
//! `OpenDocument`, `SaveOperations`, `ApplyChanges` and `Notifications`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: helper errors propagate as `Common::Enum`.
//! Schema index: this file declares its children and holds no definition of its
//! own.

use CommonLibrary::{Document, Document::Provider::Trait as _};
use async_trait::async_trait;

// Private helper modules (not re-exported)
mod OpenDocument;

mod SaveOperations;

mod ApplyChanges;

mod Notifications;

#[async_trait]
impl Document::Provider::Trait
	for crate::Environment::MountainEnvironment::MountainEnvironment
{
	async fn OpenDocument(
		&self,

		URIComponentsDTO:serde_json::Value,

		LanguageIdentifier:Option<String>,

		Content:Option<String>,
	) -> Result<url::Url, CommonLibrary::Error::Common::Enum> {
		OpenDocument::open_document(
			self,
			URIComponentsDTO,
			LanguageIdentifier,
			Content,
		)
		.await
	}

	async fn SaveDocument(
		&self,

		URI:url::Url,
	) -> Result<bool, CommonLibrary::Error::Common::Enum> {
		SaveOperations::save_document(self, URI).await
	}

	async fn SaveDocumentAs(
		&self,

		OriginalURI:url::Url,

		NewTargetURI:Option<url::Url>,
	) -> Result<Option<url::Url>, CommonLibrary::Error::Common::Enum> {
		SaveOperations::save_document_as(self, OriginalURI, NewTargetURI).await
	}

	async fn SaveAllDocuments(
		&self,

		IncludeUntitled:bool,
	) -> Result<Vec<bool>, CommonLibrary::Error::Common::Enum> {
		SaveOperations::save_all_documents(self, IncludeUntitled).await
	}

	async fn ApplyDocumentChanges(
		&self,

		URI:url::Url,

		NewVersionIdentifier:i64,

		ChangesDTOCollection:serde_json::Value,

		_IsDirtyAfterChange:bool,

		_IsUndoing:bool,

		_IsRedoing:bool,
	) -> Result<(), CommonLibrary::Error::Common::Enum> {
		ApplyChanges::apply_document_changes(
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
