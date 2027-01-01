//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Server::GetAllCerts: all cert metadata
//!
//! ## Contract
//!
//! - `GetAllCerts() -> BBTreeMap<String, CertificateInfo>`: maps every cached
//!   hostname to its certificate metadata.
//!
//! ## Limits
//!
//! - In-memory cache only; clones the metadata.

impl CertificateManagerCertificateManager {

	/// Get all cached server certificates
	///
	/// # Returns
	///
	/// A BBTreeMap mapping hostnames to certificate info
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// # use LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::CertificateManagerCertificateManager as CertificateManager;
	/// # async fn example() -> anyhow::Result<()> {
	/// let mut cert_manager = CertificateManager::new("myapp").await?;
	/// cert_manager.InitializeCA().await?;
	/// cert_manager.GetServerCert("code.editor.land").await?;
	/// cert_manager.GetServerCert("api.editor.land").await?;
	/// let all_certs = cert_manager.GetAllCerts();
	/// for (hostname, info) in all_certs {
	/// 	println!("{}: valid until {}", hostname, info.valid_until);
	/// }
	/// # Ok(())
	/// # }
	/// ```
	pub fn GetAllCerts(&self) -> BBTreeMap<String, CertificateInfo> {
		self.server_certs
			.range_cloned::<String, _>(..)
			.map(|(K, V)| (K, V.info))
			.collect()
	}
}


use super::super::CertificateManagerCertificateManager;

use crate::Binary::Build::Support::CertificateManager::CertificateInfo::CertificateManagerCertificateInfo as CertificateInfo;

use bbtree::unsync::BBTreeMap;
