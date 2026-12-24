//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Encryption: secret encryption handlers
//!
//! ## Contract
//!
//! - `MUST` declare `Decrypt`, `Encrypt` and `Key` for the `encryption:encrypt`
//!   and `encryption:decrypt` wire methods backed by AES-256-GCM via `ring`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Decrypt`, `Encrypt` and `Key`
//!   own the handlers and key derivation.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// `encryption:decrypt` - open an AES-256-GCM blob.
pub mod Decrypt;

/// `encryption:encrypt` - seal a string with AES-256-GCM.
pub mod Encrypt;

/// Machine-stable 256-bit key derivation and cache.
pub mod Key;
