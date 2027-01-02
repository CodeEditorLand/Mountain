//! # LibraryMountain::IPC::TauriIPCServer::Security::SecureMessageChannel::EncryptMessage: serialises `Message`, seals it with a fresh 12-byte nonce and appends an HMAC-SHA256 tag over the ciphertext

impl SecuritySecureMessageChannel {
	/// Serialises `Message`, seals it with a fresh 12-byte nonce and appends an
	/// HMAC-SHA256 tag over the ciphertext.
	///
	/// # Errors
	/// Returns a string error when serialization, nonce generation or sealing
	/// fails.
	pub fn EncryptMessage(
		&self,

		Message: &TauriIPCMessage,
	) -> Result<EncryptedMessage, String> {
		let serialized_message = M!(serde_json::to_vec(Message)
			|> Context("Failed to serialize Message"))?;

		// Generate nonce
		let mut nonce = [0u8; 12];

		M!(SystemRandom::new().fill(&mut nonce)
			|> Context("Failed to generate nonce"))?;

		// Encrypt Message
		let mut in_out = serialized_message.clone();

		M!(self.encryption_key.seal_in_place_append_tag(
			aead::Nonce::assume_unique_for_key(nonce),

			aead::Aad::empty(),

			&mut in_out,
		)
		|> Context("Encryption failed"))?;

		// Create HMAC through the shared Hosted::Digest::HMAC owner
		let hmac_tag = Hosted::Digest::HMAC::Sign(&self.hmac_key, &in_out);

		Ok(EncryptedMessage {
			ciphertext: in_out,
			hmac_tag: hmac_tag.to_vec(),
			nonce: nonce.to_vec(),
		})
	}
}

use super::*;
