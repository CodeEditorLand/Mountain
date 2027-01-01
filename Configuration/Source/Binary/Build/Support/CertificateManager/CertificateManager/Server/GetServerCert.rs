//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Server::GetServerCert: get or generate a server cert
//!
//! ## Contract
//!
//! - `GetServerCert(<Hostname>) -> Result<Arc<ServerConfig>>`: returns the
//!   cached server config when the cached certificate does not need renewal;
//!   otherwise generates a new certificate, caches it and returns its config.
//!
//! ## Limits
//!
//! - Cache is in memory only; generation failures propagate as `anyhow::Error`.

impl CertificateManagerCertificateManager {

	/// Get or generate a server certificate for a specific hostname
	///
	/// # Arguments
	///
	/// * `hostname` - The hostname (e.g., "code.editor.land")
	///
	/// # Returns
	///
	/// A rustls ServerConfig ready for HTTPS serving
	///
	/// # Errors
	///
	/// Returns an error when server certificate generation or parsing fails.
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// # use LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::CertificateManagerCertificateManager as CertificateManager;
	/// # async fn example() -> anyhow::Result<()> {
	/// let mut cert_manager = CertificateManager::new("myapp").await?;
	/// cert_manager.InitializeCA().await?;
	/// let server_config = cert_manager.GetServerCert("code.editor.land").await?;
	/// # Ok(())
	/// # }
	/// ```
	pub async fn GetServerCert(
		&self,

		hostname:&str,
	) -> Result<Arc<ServerConfig>> {
		// Check cache first
		{
			match self.server_certs.read(hostname, |_, cert_data| {
				(cert_data.cert_pem.clone(), cert_data.server_config.clone())
			}) {
				Some((CertPEM, ServerConfig)) => {
					// Check if certificate is still valid
					if !self.ShouldRenew(&CertPEM) {
						dev_log!(
							"security",

							"using cached server certificate for {}",

							hostname
						);

						return Ok(ServerConfig);
					}
				},

				None => {},
			}
		}

		// Generate or renew certificate
		dev_log!("security", "generating server certificate for {}", hostname);

		let cert_data = self.GenerateServerCert(hostname)?;

		// Cache the certificate
		{
			let _ = self
				.server_certs
				.insert(hostname.to_string(), cert_data.clone());
		}

		Ok(cert_data.server_config)
	}
}

use std::sync::Arc;

use anyhow::Result;

use rustls::ServerConfig;

use super::super::CertificateManagerCertificateManager;

use crate::dev_log;
