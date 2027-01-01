//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Server::GetServerCertInfo: one cert's metadata
//!
//! ## Contract
//!
//! - `GetServerCertInfo(<Hostname>) -> Option<CertificateInfo>`: returns the
//!   cached metadata for the hostname, or `None` when no certificate is cached.
//!
//! ## Limits
//!
//! - Does not generate or renew a certificate.

impl CertificateManagerCertificateManager {

	/// Get information about a server certificate
	///
	/// # Arguments
	///
	/// * `hostname` - The hostname (e.g., "code.editor.land")
	///
	/// # Returns
	///
	/// CertificateInfo if the certificate exists
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// # use LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::CertificateManagerCertificateManager as CertificateManager;
	/// # async fn example() -> anyhow::Result<()> {
	/// let mut cert_manager = CertificateManager::new("myapp").await?;
	/// cert_manager.InitializeCA().await?;
	/// cert_manager.GetServerCert("code.editor.land").await?;
	/// let info = cert_manager.GetServerCertInfo("code.editor.land").unwrap();
	/// println!("Certificate valid until: {}", info.valid_until);
	/// # Ok(())
	/// # }
	/// ```
	pub fn GetServerCertInfo(&self, hostname:&str) -> Option<CertificateInfo> {
		self.server_certs.read(hostname, |_, d| d.info.clone())
	}
}

use super::super::CertificateManagerCertificateManager;

use crate::Binary::Build::Support::CertificateManager::CertificateInfo::CertificateManagerCertificateInfo as CertificateInfo;
