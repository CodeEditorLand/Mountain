//! # LibraryMountain::IPC::TauriIPCServer::Security::SecureMessageChannel::New: generates fresh random AES-256-GCM and HMAC-SHA256 keys

impl SecuritySecureMessageChannel {
	/// Generates fresh random AES-256-GCM and HMAC-SHA256 keys.
	///
	/// # Errors
	/// Returns a string error when the system RNG fails or the AES key is
	/// rejected.
	pub fn new() -> Result<Self, String> {
		let rng = SystemRandom::new();

		// Generate encryption key
		let mut encryption_key_bytes = vec![0u8; 32];

		M!(rng.fill(&mut encryption_key_bytes)
			|> Context("Failed to generate encryption key"))?;

		let encryption_key = LessSafeKey::new(
			M!(UnboundKey::new(&AES_256_GCM, &encryption_key_bytes)
			|> Context("Failed to create unbound key"))?,
		);

		// Generate HMAC key
		let mut hmac_key = vec![0u8; 32];

		M!(rng.fill(&mut hmac_key) |> Context("Failed to generate HMAC key"))?;

		Ok(Self { encryption_key, hmac_key })
	}
}

use super::*;
