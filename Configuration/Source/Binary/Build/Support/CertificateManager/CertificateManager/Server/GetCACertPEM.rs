//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Server::GetCACertPEM: cached CA PEM
//!
//! ## Contract
//!
//! - `GetCACertPEM() -> Option<Vec<u8>>`: returns a clone of the cached CA
//!   certificate PEM, or `None` before `InitializeCA`.
//!
//! ## Limits
//!
//! - Never exposes the CA private key.

impl CertificateManagerCertificateManager {

	/// Get the CA certificate in PEM format
	///
	/// This can be used to install the CA in the system trust store
	/// or configure the webview to trust it.
	///
	/// # Returns
	///
	/// CA certificate PEM, or None if CA is not initialized
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// # use LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::CertificateManagerCertificateManager as CertificateManager;
	/// # async fn example() -> anyhow::Result<()> {
	/// let mut cert_manager = CertificateManager::new("myapp").await?;
	/// cert_manager.InitializeCA().await?;
	/// let ca_cert = cert_manager.GetCACertPEM().unwrap();
	/// println!("CA Certificate:\n{}", String::from_utf8_lossy(&ca_cert));
	/// # Ok(())
	/// # }
	/// ```
	pub fn GetCACertPEM(&self) -> Option<Vec<u8>> { self.ca_cert.clone() }
}

use super::super::CertificateManagerCertificateManager;
