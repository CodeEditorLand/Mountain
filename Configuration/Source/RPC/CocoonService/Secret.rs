//! # LibraryMountain::RPC::CocoonService::Secret: secret-storage handlers
//!
//! ## Contract
//!
//! - `MUST` delegate each secret-storage RPC entry to its child module.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `DeleteSecret`, `GetSecret` and
//!   `StoreSecret` own secret storage.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// DeleteSecret handler: removes a stored secret.
pub mod DeleteSecret;

/// GetSecret handler: retrieves a stored secret.
pub mod GetSecret;

/// StoreSecret handler: stores a secret securely.
pub mod StoreSecret;
