//! # LibraryMountain::Environment::Workspace::DocumentProvider::DocumentMetadata: document metadata methods

/// Updates the read-only flag of an open document.
pub mod SetDocumentReadonly;

/// Updates the encoding of an open document.
pub mod SetDocumentEncoding;

/// Reloads an open document from disk.
pub mod RevertDocument;
