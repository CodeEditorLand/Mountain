//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Encoding: PEM codecs
//!
//! ## Contract
//!
//! - `CertDERToPEM::Fn(<Der>) -> Result<Vec<u8>>`: wraps DER in a `CERTIFICATE`
//!   PEM block.
//! - `PrivateKeyDERToPEM::Fn(<Der>) -> Result<Vec<u8>>`: wraps DER in a
//!   `PRIVATE KEY` PEM block.
//! - `PEMToDER::Fn(<Pem>, <Label>) -> Result<Vec<u8>>`: parses a PEM block and
//!   checks its label.
//!
//! ## Limits
//!
//! - PEM parse/UTF-8/label failures return `anyhow::Error`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Encode a DER certificate as PEM.
pub mod CertDERToPEM;

/// Encode a DER private key as PEM.
pub mod PrivateKeyDERToPEM;

/// Decode a PEM block to DER bytes.
pub mod PEMToDER;
