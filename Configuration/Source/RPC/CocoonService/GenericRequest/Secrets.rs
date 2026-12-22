//! # LibraryMountain::RPC::CocoonService::GenericRequest::Secrets: secret-storage handlers
//!
//! ## Contract
//!
//! - Declares `Delete`, `Get` and `Store`, one module per secret-storage
//!   request.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Delete`, `Get` and `Store` own
//!   secret storage.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Removes a stored secret.
pub mod Delete;

/// Reads a stored secret.
pub mod Get;

/// Stores a secret value.
pub mod Store;
