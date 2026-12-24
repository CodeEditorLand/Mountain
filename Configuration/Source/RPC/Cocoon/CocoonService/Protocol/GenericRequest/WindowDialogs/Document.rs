//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::WindowDialogs::Document: document handlers
//!
//! ## Contract
//!
//! - Declares the four document-domain handler modules: `ApplyEdit`,
//!   `OpenDocument`, `SaveAll` and `ShowTextDocument`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own their handlers.

/// Applies a list of edits to a document.
pub mod ApplyEdit;

/// Opens a document in a view column.
pub mod OpenDocument;

/// Saves every dirty document.
pub mod SaveAll;

/// Opens a document and returns success.
pub mod ShowTextDocument;
