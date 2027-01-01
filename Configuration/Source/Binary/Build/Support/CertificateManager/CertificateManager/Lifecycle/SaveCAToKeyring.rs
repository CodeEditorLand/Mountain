//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Lifecycle::SaveCAToKeyring: save the CA to keyring
//!
//! ## Contract
//!
//! - `SaveCAToKeyring(<Cert>, <Key>) -> Result<()>`: writes the CA certificate
//!   and key PEMs to the OS keyring as UTF-8 strings.
//! - Selects the platform keyring default store on first use through the shared
//!   `Environment::Language::SecretProvider::EnsureKeyringStore::Fn` owner
//!   before creating entries, so CA writes work when no secret operation ran
//!   earlier in the process.
//!
//! ## Limits
//!
//! - UTF-8 and keyring write failures propagate as `anyhow::Error`.

impl CertificateManagerCertificateManager {
	/// Save CA certificate and key to keyring
	pub(super) fn SaveCAToKeyring(
		&self,

		cert: &[u8],

		key: &[u8],
	) -> Result<()> {
		EnsureKeyringStore::Fn();

		let keyring_entry_cert = Entry::new(
			Self::KeyringService,
			&format!("{}:{}", self.app_id, Self::KeyringCACertificate),
		)
		.map_err(|e| {
			anyhow::anyhow!("Failed to create keyring entry: {}", e)
		})?;

		let keyring_entry_key = Entry::new(
			Self::KeyringService,
			&format!("{}:{}", self.app_id, Self::KeyringCAKey),
		)
		.map_err(|e| {
			anyhow::anyhow!("Failed to create keyring entry: {}", e)
		})?;

		// Store as PEM strings
		let cert_str = String::from_utf8(cert.to_vec())
			.map_err(|e| anyhow::anyhow!("Invalid CA cert UTF-8: {}", e))?;

		let key_str = String::from_utf8(key.to_vec())
			.map_err(|e| anyhow::anyhow!("Invalid CA key UTF-8: {}", e))?;

		keyring_entry_cert.set_password(&cert_str).map_err(|e| {
			anyhow::anyhow!("Failed to save CA cert to keyring: {}", e)
		})?;

		keyring_entry_key.set_password(&key_str).map_err(|e| {
			anyhow::anyhow!("Failed to save CA key to keyring: {}", e)
		})?;

		dev_log!("security", "CA certificate saved to keyring");

		Ok(())
	}
}

use anyhow::Result;
use keyring_core::Entry;

use crate::{
	Environment::Language::SecretProvider::EnsureKeyringStore,
	dev_log,
};
use super::super::CertificateManagerCertificateManager;
