//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Lifecycle::InitializeCA: initialize the CA
//!
//! ## Contract
//!
//! - `InitializeCA() -> Result<()>`: loads the CA certificate and key from the
//!   OS keyring, or generates a new self-signed CA, stores it in the keyring
//!   and caches both PEMs.
//!
//! ## Limits
//!
//! - Keyring access, CA generation or storage failures propagate as
//!   `anyhow::Error`.

impl CertificateManagerCertificateManager {

	/// Initialize or load the CA certificate
	///
	/// Attempts to load the CA certificate from the keyring.
	/// If not found, it generates a new self-signed CA and stores it.
	///
	/// # Errors
	///
	/// Returns an error when keyring access, CA generation or keyring storage
	/// fails.
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// # use LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::CertificateManagerCertificateManager as CertificateManager;
	/// # async fn example() -> anyhow::Result<()> {
	/// let mut cert_manager = CertificateManager::new("myapp").await?;
	/// cert_manager.InitializeCA().await?;
	/// # Ok(())
	/// # }
	/// ```
	pub async fn InitializeCA(&mut self) -> Result<()> {
		match self.LoadCAFromKeyring()? {
			Some((cert, key)) => {
				dev_log!("security", "loading CA certificate from keyring");

				self.ca_cert = Some(cert.clone());

				self.ca_key = Some(key.clone());

				dev_log!("security", "CA certificate loaded successfully");
			},

			_ => {
				dev_log!(
					"security",

					"CA certificate not found in keyring, generating new CA"
				);

				let (cert, key) = self.GenerateCACert()?;

				// Store in keyring
				self.SaveCAToKeyring(&cert, &key)?;

				self.ca_cert = Some(cert.clone());

				self.ca_key = Some(key);

				dev_log!("security", "new CA certificate generated and stored");
			},
		}

		Ok(())
	}
}

use anyhow::Result;

use super::super::CertificateManagerCertificateManager;

use crate::dev_log;
