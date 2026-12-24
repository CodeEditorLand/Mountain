//! # LibraryMountain::Environment::Workspace::DocumentProvider::Metadata: document metadata mutations
//!
//! ## Contract
//!
//! - `SetDocumentReadonly(<Environment>, <URI>, <IsReadonly>) -> Result<bool,
//!   Error_Common::Enum>`: updates `IsReadonly` on the open document and sends
//!   `$acceptReadonlyStateChanged` through `Notifications`; returns whether the
//!   stored flag differed.
//! - `SetDocumentEncoding(<Environment>, <URI>, <Encoding>) -> Result<bool,
//!   Error_Common::Enum>`: rejects an empty encoding, updates `Encoding` on the
//!   open document and sends `$acceptEncodingChanged` through `Notifications`;
//!   returns whether the stored encoding differed.
//! - `RevertDocument(<Environment>, <URI>) -> Result<bool,
//!   Error_Common::Enum>`: reloads an open `file://` document from disk,
//!   replaces its lines/EOL, clears `IsDirty`, bumps its version and sends a
//!   full-content `$acceptModelChanged` plus `$acceptDirtyStateChanged`.
//! - `MUST` refuse unknown URIs with `InvalidArgument`; non-file revert URIs
//!   and non-UTF-8 disk content are refused as well.
//!
//! ## Limits
//!
//! - The metadata mutations only touch the in-memory open-document mirror; they
//!   do not write to disk or re-decode the file.

/// Updates the read-only flag of an open document.
pub mod SetDocumentReadonly;

/// Updates the encoding of an open document.
pub mod SetDocumentEncoding;

/// Reloads an open document from disk.
pub mod RevertDocument;

use super::Notifications;
