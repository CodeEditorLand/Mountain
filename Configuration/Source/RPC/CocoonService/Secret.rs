//! # Mountain::RPC::CocoonService::Secret: secret-storage handlers
//!
//! ## What this is
//!
//! Secret-storage domain handlers for `CocoonService`: `DeleteSecret::Fn`,
//! `GetSecret::Fn` and `StoreSecret::Fn`; it declares all three children and
//! holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own secret
//!   storage.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// DeleteSecret handler: removes a stored secret.
pub mod DeleteSecret;

/// GetSecret handler: retrieves a stored secret.
pub mod GetSecret;

/// StoreSecret handler: stores a secret securely.
pub mod StoreSecret;
