//! # LibraryMountain::Environment::Workspace::DocumentProvider: document provider facade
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
//! - `MUST` propagate helper errors as `Common::ErrorCommon`.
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

/// Inherent document-metadata methods on `MountainEnvironment`.
pub mod DocumentMetadata;

/// `Document::Provider::Trait` implementation for `MountainEnvironment`.
pub mod Contract;
