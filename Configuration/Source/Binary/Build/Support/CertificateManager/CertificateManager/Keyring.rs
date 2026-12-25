//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Keyring: keyring names
//!
//! ## Contract
//!
//! - `KeyringService::Const`: keyring service name (`CodeEditorLand-TLS`).
//! - `KeyringCACertificate::Const`: keyring entry suffix for the CA
//!   certificate.
//! - `KeyringCAKey::Const`: keyring entry suffix for the CA private key.
//!
//! ## Limits
//!
//! - Names only; no keyring access.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Keyring service name.
pub mod KeyringService;

/// Keyring entry name for the CA certificate.
pub mod KeyringCACertificate;

/// Keyring entry name for the CA private key.
pub mod KeyringCAKey;
