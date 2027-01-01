//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::WithTLS: TLS registry
//!
//! ## Contract
//!
//! - `WithTLS(<CertificateManager>) -> Struct`: creates an empty registry with
//!   the given certificate manager for HTTPS support.
//!
//! ## Limits
//!
//! - Certificates are provisioned on demand, not at construction.

impl ServiceRegistryServiceRegistry {
	/// Create a new ServiceRegistry instance with TLS support
	///
	/// # Parameters
	///
	/// * `cert_manager` - Certificate manager for provisioning TLS certificates
	///
	/// Returns a registry ready to accept both HTTP and HTTPS service
	/// registrations.
	pub fn WithTLS(
		cert_manager: Arc<std::sync::Mutex<CertificateManager>>,
	) -> Self {
		dev_log!(
			"lifecycle",
			"[ServiceRegistry] Creating new ServiceRegistry with TLS support"
		);

		Self {
			cert_manager: Some(cert_manager),

			services: Arc::new(BBTreeMap::new()),
		}
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use super::ServiceRegistryServiceRegistry;
use crate::{
	Binary::Build::Support::CertificateManager::CertificateManager::CertificateManagerCertificateManager as CertificateManager,
	dev_log,
};
