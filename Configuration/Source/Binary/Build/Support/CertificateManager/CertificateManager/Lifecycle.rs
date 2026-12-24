//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Lifecycle: CA lifecycle
//!
//! ## Contract
//!
//! - `new::Fn(<AppId>) -> Result<Struct>`: creates an empty manager.
//! - `InitializeCA::Fn()`: loads the CA certificate and key from the keyring,
//!   or generates and stores a self-signed CA when absent.
//! - `GenerateCACert::Fn() -> (cert_pem, key_pem)`: generates a self-signed
//!   ECDSA P-256 CA valid for `CAValidityDays`.
//! - `LoadCAFromKeyring::Fn() -> Option<(cert_pem, key_pem)>`: reads the CA
//!   pair from the OS keyring.
//! - `SaveCAToKeyring::Fn(<Cert>, <Key>)`: writes the CA pair to the OS
//!   keyring.
//!
//! ## Limits
//!
//! - Keyring failures propagate as `anyhow::Error`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Create a new certificate manager.
pub mod new;

/// Initialize or load the CA certificate.
pub mod InitializeCA;

/// Generate a new self-signed CA certificate.
pub mod GenerateCACert;

/// Load the CA certificate and key from the keyring.
pub mod LoadCAFromKeyring;

/// Save the CA certificate and key to the keyring.
pub mod SaveCAToKeyring;
