//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager: the certificate manager type
//!
//! ## Contract
//!
//! - `CertificateManagerCertificateManager`: manages a root CA certificate and
//!   generates self-signed server certificates; methods and associated
//!   constants live in the `Lifecycle`, `Server`, `Encoding`, `Validity`,
//!   `Keyring` and `Policy` categories.
//! - `MUST NOT` log or expose private keys.
//!
//! ## Limits
//!
//! - Server certificates are self-signed, not signed by the stored CA.
//! - The server certificate cache is in memory only.

/// CA load/generate, keyring load/save and construction.
pub mod Lifecycle;

/// Server certificate lookup, generation, renewal and metadata.
pub mod Server;

/// PEM/DER encoding and decoding helpers.
pub mod Encoding;

/// Certificate metadata extraction and validity parsing.
pub mod Validity;

/// Keyring service and entry names.
pub mod Keyring;

/// Validity periods and renewal threshold.
pub mod Policy;

/// Unit tests for PEM encoding and decoding.
#[cfg(test)]
mod Test;

/// Main certificate manager for TLS infrastructure
///
/// Manages a root CA certificate and generates server certificates as needed.
/// The CA certificate is persisted in the OS keyring for security.
pub struct CertificateManagerCertificateManager {
	/// Application identifier for keyring storage
	app_id: String,

	/// CA certificate PEM (cached from keyring)
	ca_cert: Option<Vec<u8>>,

	/// CA private key PEM (cached from keyring)
	ca_key: Option<Vec<u8>>,

	/// Cached server certificates (hostname -> cert data)
	server_certs: Arc<BBTreeMap<String, ServerCertData>>,
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use super::ServerCertData::CertificateManagerServerCertData as ServerCertData;
