//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Server::BuildServerConfig: server config wrapper
//!
//! ## Contract
//!
//! - `BuildServerConfig(<Hostname>) -> Result<Arc<ServerConfig>>`: delegates to
//!   `GetServerCert`, propagating its errors.
//!
//! ## Limits
//!
//! - Convenience wrapper only.

impl CertificateManagerCertificateManager {

	/// Build a ServerConfig for a specific hostname
	///
	/// This is a convenience wrapper around GetServerCert().
	///
	/// # Arguments
	///
	/// * `hostname` - The hostname (e.g., "code.editor.land")
	///
	/// # Errors
	///
	/// Propagates errors from `GetServerCert`.
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// # use LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::CertificateManagerCertificateManager as CertificateManager;
	/// # async fn example() -> anyhow::Result<()> {
	/// let mut cert_manager = CertificateManager::new("myapp").await?;
	/// cert_manager.InitializeCA().await?;
	/// let server_config =
	/// 	cert_manager.BuildServerConfig("code.editor.land").await?;
	/// # Ok(())
	/// # }
	/// ```
	pub async fn BuildServerConfig(
		&self,

		hostname:&str,
	) -> Result<Arc<ServerConfig>> {
		self.GetServerCert(hostname).await
	}
}

use std::sync::Arc;

use anyhow::Result;

use rustls::ServerConfig;

use super::super::CertificateManagerCertificateManager;
