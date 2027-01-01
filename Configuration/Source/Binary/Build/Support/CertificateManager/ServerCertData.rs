//! # LibraryMountain::Binary::Build::Support::CertificateManager::ServerCertData: cached server certificate
//!
//! ## Contract
//!
//! - `CertificateManagerServerCertData`: one cached server certificate with PEM
//!   certificate/key, rustls `ServerConfig`, `CertificateInfo` and validity end
//!   time.
//!
//! ## Limits
//!
//! - In-memory only; the private key PEM is never logged.

/// Server certificate data including PEM formats and rustls configuration
#[derive(Clone)]
pub(crate) struct CertificateManagerServerCertData {
	/// Certificate in PEM format
	pub(crate) cert_pem: Vec<u8>,

	/// Private key in PEM format
	pub(crate) key_pem: Vec<u8>,

	/// rustls ServerConfig for serving TLS
	pub(crate) server_config: Arc<ServerConfig>,

	/// Certificate info
	pub(crate) info: CertificateInfo,

	/// Validity end time
	pub(crate) valid_until: DateTime<Utc>,
}

use std::sync::Arc;

use chrono::{DateTime, Utc};
use rustls::ServerConfig;

use crate::Binary::Build::Support::CertificateManager::CertificateInfo::CertificateManagerCertificateInfo as CertificateInfo;
