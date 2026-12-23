//! # LibraryMountain::Environment::DocumentProvider: document provider facade
//!
//! ## Contract
//!
//! - `Document::Provider::Trait` for `MountainEnvironment`: the impl delegates
//!   `OpenDocument`, `SaveDocument`, `SaveDocumentAs`, `SaveAllDocuments` and
//!   `ApplyDocumentChanges` to private `OpenDocument`, `SaveOperations` and
//!   `ApplyChanges`; `Notifications` sends the Cocoon lifecycle notifications.
//!   `OnDidOpenDocument`, `OnDidCloseDocument`, `OnDidChangeDocument`,
//!   `OnWillSaveDocument` and `OnDidSaveDocument` subscribe the listener handle
//!   through `SubscriptionProvider` on the matching `workspace.onDid*` /
//!   `workspace.onWillSave*` channels and return `Ok(())`.
//! - Inherent metadata operations `SetDocumentReadonly`, `SetDocumentEncoding`
//!   and `RevertDocument` update the open-document mirror and send
//!   `$acceptReadonlyStateChanged`, `$acceptEncodingChanged`, a full-content
//!   `$acceptModelChanged` and `$acceptDirtyStateChanged` through
//!   `DocumentProvider::Metadata`/`Notifications`.
//! - `MUST` propagate helper errors as `Common::Enum`.
//!
//! ## Limits
//!
//! - Nothing at this level beyond the inherent metadata delegates: each child
//!   owns its document operation.
//! - `OnDid*`/`OnWillSaveDocument` record listener handles in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only and delivers
//!   nothing; document lifecycle notifications are sent out-of-band through
//!   Cocoon's `$acceptModelAdded`/`$acceptModelChanged`/`$acceptModelSaved`/
//!   `$acceptModelRemoved` notifications plus the document-metadata
//!   `$acceptModelLanguageChanged` / `$acceptDirtyStateChanged` /
//!   `$acceptReadonlyStateChanged` / `$acceptEncodingChanged` notifications
//!   (`DocumentProvider::Notifications`) and `sky://` events.
//! - The inherent metadata operations are reachable over the Wind model
//!   channel: `model:setReadonly`, `model:setEncoding` and `model:revert`
//!   (`IPC/WindServiceHandlers/Model/Model{SetReadonly,SetEncoding,Revert}.rs`)
//!   call `SetDocumentReadonly`, `SetDocumentEncoding` and `RevertDocument`.
//!   The command palette has no dedicated commands for them; callers use the
//!   channel or the provider-level methods.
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
pub(crate) mod Notifications;

/// Updates document read-only/encoding metadata and reverts documents.
mod Metadata;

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
		Metadata::SetDocumentReadonly(self, URI, IsReadonly).await
	}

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
		Metadata::SetDocumentEncoding(self, URI, Encoding).await
	}

	/// Reloads the open `file://` document at `URI` from disk, clears its dirty
	/// flag and notifies Cocoon via a full-content `$acceptModelChanged` and
	/// `$acceptDirtyStateChanged`.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the URI is not a file URI, the document is
	/// not open or the file cannot be read as UTF-8.
	pub(crate) async fn RevertDocument(
		&self,

		URI:&url::Url,
	) -> Result<bool, Common::Error::Common::Enum> {
		Metadata::RevertDocument(self, URI).await
	}
}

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

	/// Subscribes to `workspace.onDidOpenTextDocument` for `ListenerHandle`.
	async fn OnDidOpenDocument(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Error::Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"workspace.onDidOpenTextDocument",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onDidCloseTextDocument` for `ListenerHandle`.
	async fn OnDidCloseDocument(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Error::Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"workspace.onDidCloseTextDocument",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onDidChangeTextDocument` for `ListenerHandle`.
	async fn OnDidChangeDocument(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Error::Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"workspace.onDidChangeTextDocument",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onWillSaveTextDocument` for `ListenerHandle`.
	async fn OnWillSaveDocument(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Error::Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"workspace.onWillSaveTextDocument",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onDidSaveTextDocument` for `ListenerHandle`.
	async fn OnDidSaveDocument(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Error::Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"workspace.onDidSaveTextDocument",

			ListenerHandle,
		);

		Ok(())
	}
}
