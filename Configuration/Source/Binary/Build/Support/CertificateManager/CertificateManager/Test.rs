//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Test: PEM codec tests
//!
//! ## Contract
//!
//! - `MUST` prove PEM encoding and decoding round-trip certificate and
//!   private-key bytes; each child owns one proof.
//!
//! ## Limits
//!
//! - Test-only; no production behaviour.

mod PEMEncoding;

mod PrivateKeyPEMEncoding;
