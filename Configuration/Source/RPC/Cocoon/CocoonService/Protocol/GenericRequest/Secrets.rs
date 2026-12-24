//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Secrets: secret-storage handlers
//!
//! ## Contract
//!
//! - Declares `Delete`, `DeletePassword`, `Get`, `GetPassword`, `SetPassword`
//!   and `Store`, one module per secret-storage request.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Delete`, `DeletePassword`,
//!   `Get`, `GetPassword`, `SetPassword` and `Store` own secret storage.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Removes a stored secret.
pub mod Delete;

pub mod DeletePassword;

/// Reads a stored secret.
pub mod Get;

/// Reads a stored MainThread password as a raw string.
pub mod GetPassword;

/// Stores a MainThread password.
pub mod SetPassword;

/// Stores a secret value.
pub mod Store;
