//! # LibraryMountain::IPC::TauriIPCServer::Security::SecureMessageChannel::DecryptMessage: verifies the HMAC, decrypts the ciphertext and deserialises the message

impl SecuritySecureMessageChannel {
	/// Verifies the HMAC, decrypts the ciphertext and deserialises the message.
	///
	/// # Errors
	/// Returns a string error on HMAC mismatch, a non-12-byte nonce, AEAD
	/// failure or bad JSON.
	pub fn DecryptMessage(
		&self,

		encrypted: &EncryptedMessage,
	) -> Result<TauriIPCMessage, String> {
		crate::IPC::TauriIPCServer::DecryptMessage::Fn(self, encrypted)
	}
}

use super::*;
