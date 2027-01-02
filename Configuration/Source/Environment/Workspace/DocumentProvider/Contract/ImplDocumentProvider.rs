//! # LibraryMountain::Environment::Workspace::DocumentProvider::Contract::ImplDocumentProvider: opens a document and returns its URI

#[async_trait]
impl Document::Provider::DocumentProviderTrait
	for crate::Environment::MountainEnvironment::MountainEnvironment
{
	/// Opens a document and returns its URI.
	async fn OpenDocument(
		&self,

		URIComponentsDTO: serde_json::Value,

		LanguageIdentifier: Option<String>,

		Content: Option<String>,
	) -> Result<url::Url, Common::Error::Common::ErrorCommon> {
		OpenDocument::OpenDocument::Fn(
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

		URI: url::Url,
	) -> Result<bool, Common::Error::Common::ErrorCommon> {
		SaveOperations::SaveDocument::Fn(self, URI).await
	}

	/// Saves the document at `OriginalURI` to a new location.
	async fn SaveDocumentAs(
		&self,

		OriginalURI: url::Url,

		NewTargetURI: Option<url::Url>,
	) -> Result<Option<url::Url>, Common::Error::Common::ErrorCommon> {
		SaveOperations::SaveDocumentAs::Fn(self, OriginalURI, NewTargetURI)
			.await
	}

	/// Saves every dirty document, optionally including non-file documents.
	async fn SaveAllDocuments(
		&self,

		IncludeUntitled: bool,
	) -> Result<Vec<bool>, Common::Error::Common::ErrorCommon> {
		SaveOperations::SaveAllDocuments::Fn(self, IncludeUntitled).await
	}

	/// Applies content changes to the document at `URI`.
	async fn ApplyDocumentChanges(
		&self,

		URI: url::Url,

		NewVersionIdentifier: i64,

		ChangesDTOCollection: serde_json::Value,

		_IsDirtyAfterChange: bool,

		_IsUndoing: bool,

		_IsRedoing: bool,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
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

	/// Subscribes to `workspace.onDidOpenTextDocument` for `ListenerHandle`.
	async fn OnDidOpenDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"workspace.onDidOpenTextDocument",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onDidCloseTextDocument` for `ListenerHandle`.
	async fn OnDidCloseDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"workspace.onDidCloseTextDocument",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onDidChangeTextDocument` for `ListenerHandle`.
	async fn OnDidChangeDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"workspace.onDidChangeTextDocument",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onWillSaveTextDocument` for `ListenerHandle`.
	async fn OnWillSaveDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"workspace.onWillSaveTextDocument",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onDidSaveTextDocument` for `ListenerHandle`.
	async fn OnDidSaveDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"workspace.onDidSaveTextDocument",

			ListenerHandle,
		);

		Ok(())
	}
}

use Common::{Document, Document::Provider::DocumentProviderTrait as _};
use async_trait::async_trait;

use super::super::{ApplyChanges, OpenDocument, SaveOperations};
