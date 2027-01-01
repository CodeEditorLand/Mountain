//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Server::RenewCertificate: force renewal
//!
//! ## Contract
//!
//! - `RenewCertificate(<Hostname>) -> Result<()>`: evicts the cached
//!   certificate and generates and caches a new one.
//!
//! ## Limits
//!
//! - Generation failures propagate as `anyhow::Error`.

impl CertificateManagerCertificateManager {

	/// Force renewal of a server certificate
	///
	/// # Arguments
	///
	/// * `hostname` - The hostname whose certificate should be renewed
	///
	/// # Errors
	///
	/// Returns an error when server certificate generation fails.
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// # use LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::CertificateManagerCertificateManager as CertificateManager;
	/// # async fn example() -> anyhow::Result<()> {
	/// let mut cert_manager = CertificateManager::new("myapp").await?;
	/// cert_manager.InitializeCA().await?;
	/// cert_manager.RenewCertificate("code.editor.land").await?;
	/// # Ok(())
	/// # }
	/// ```
	pub async fn RenewCertificate(&mut self, hostname:&str) -> Result<()> {
		dev_log!("security", "forcing renewal of certificate for {}", hostname);

		// Remove from cache
		self.server_certs.remove(hostname);

		// Generate new certificate
		let cert_data = self.GenerateServerCert(hostname)?;

		// Cache the new certificate
		let _ = self.server_certs.insert(hostname.to_string(), cert_data);

		dev_log!("security", "certificate renewed for {}", hostname);

		Ok(())
	}
}

use anyhow::Result;

use super::super::CertificateManagerCertificateManager;

use crate::dev_log;
