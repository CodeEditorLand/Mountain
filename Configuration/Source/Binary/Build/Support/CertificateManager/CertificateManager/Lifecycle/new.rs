//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Lifecycle::new: construct a manager
//!
//! ## Contract
//!
//! - `new(<AppID>) -> Result<Struct>`: creates an empty certificate manager
//!   with no cached CA and an empty server certificate map.
//!
//! ## Limits
//!
//! - Never returns `Err`; the `Result` matches the async constructor signature.

impl CertificateManagerCertificateManager {
	/// Create a new CertificateManager instance
	///
	/// # Arguments
	///
	/// * `app_id` - Application identifier for keyring storage
	///
	/// # Errors
	///
	/// Never returns `Err`; the `Result` matches the async constructor
	/// signature.
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// # use LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::CertificateManagerCertificateManager as CertificateManager;
	/// # async fn example() -> anyhow::Result<()> {
	/// let cert_manager = CertificateManager::new("myapp").await?;
	/// # Ok(())
	/// # }
	/// ```
	pub async fn new(app_id: &str) -> Result<Self> {
		Ok(Self {
			app_id: app_id.to_string(),
			ca_cert: None,
			ca_key: None,
			server_certs: Arc::new(BBTreeMap::new()),
		})
	}
}

use std::sync::Arc;

use anyhow::Result;
use bbtree::BBTreeMap;

use super::super::CertificateManagerCertificateManager;
