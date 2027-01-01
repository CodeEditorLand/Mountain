//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Lifecycle::LoadCAFromKeyring: load the CA from keyring
//!
//! ## Contract
//!
//! - `LoadCAFromKeyring() -> Result<Option<(cert_pem, key_pem)>>`: reads the CA
//!   certificate and key from the OS keyring; returns `None` when the
//!   certificate entry is missing.
//! - Selects the platform keyring default store on first use through the shared
//!   `Environment::Language::SecretProvider::EnsureKeyringStore::Fn` owner
//!   before creating entries, so CA reads work when no secret operation ran
//!   earlier in the process.
//!
//! ## Limits
//!
//! - Keyring creation, password-read and UTF-8 failures propagate as
//!   `anyhow::Error`.

impl CertificateManagerCertificateManager {

	/// Load CA certificate and key from keyring
	///
	/// Returns Some((cert_pem, key_pem)) if found, None otherwise.
	pub(super) fn LoadCAFromKeyring(
		&self,
	) -> Result<Option<(Vec<u8>, Vec<u8>)>> {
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

		dev_log!("security", "CA certificate loaded from keyring");

		Ok(Some((
			match keyring_entry_cert.get_password() {
				Ok(s) => s.into_bytes(),

				Err(KeyringError::NoEntry) => return Ok(None),

				Err(e) => return Err(e.into()),
			},

			keyring_entry_key
				.get_password()
				.map_err(|e| {
					anyhow::anyhow!("Failed to load CA key from keyring: {}", e)
				})?
				.into_bytes(),
		)))
	}
}

use anyhow::Result;

use keyring_core::{Entry, Error as KeyringError};

use crate::{
	Environment::Language::SecretProvider::EnsureKeyringStore,
	dev_log,
};

use super::super::CertificateManagerCertificateManager;
