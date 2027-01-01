//! # LibraryMountain::IPC::TauriIPCServer::DecryptMessage: verify, open and decode
//! one encrypted IPC envelope
//!
//! ## Contract
//!
//! - `Fn(Channel:&SecureMessageChannel, encrypted:&EncryptedMessage) ->
//!   Result<TauriIPCMessage, String>`: verifies the HMAC-SHA256 tag over
//!   `encrypted.ciphertext`, opens AES-256-GCM in place with the 12-byte
//!   `encrypted.nonce`, truncates the authentication tag and deserialises the
//!   JSON payload.
//! - `MUST NOT` accept a ciphertext whose HMAC tag does not match (mechanism:
//!   `Hosted::Digest::HMAC::Verify`).
//! - Refuses a tag mismatch (`"HMAC verification failed"`), a non-12-byte nonce
//!   (`"Invalid nonce length"`), an AEAD failure (`"Decryption failed:
//!   <cause>"`) or a non-JSON payload (`"Failed to deserialize Message:
//!   <cause>"`) (mechanism: `Result`).
//! - The decrypted payload decodes through `Hosted::Boundary::Decode::Fn` with
//!   the shared default bounds, then deserialises from the checked value into
//!   `TauriIPCMessage`; non-UTF-8, malformed, boundary-rejected and
//!   shape-mismatched payloads all keep the `"Failed to deserialize Message:
//!   <cause>"` error prefix.
//!
//! ## Limits
//!
//! - Passes `Aad::empty()` to `open_in_place`: no associated data is
//!   authenticated.
//! - Does not verify a key identity or rotate keys; the channel's keys are
//!   whatever `SecureMessageChannel` holds.

/// Verifies the HMAC, opens the ciphertext and deserialises the message.
///
/// # Errors
/// Returns a string error on HMAC mismatch, a non-12-byte nonce, AEAD
/// failure or invalid JSON.
pub(crate) fn Fn(
	Channel: &SecureMessageChannel,

	encrypted: &EncryptedMessage,
) -> Result<TauriIPCMessage, String> {
	if !Hosted::Digest::HMAC::Verify(
		&Channel.hmac_key,
		&encrypted.ciphertext,
		&encrypted.hmac_tag,
	) {
		return Err(String::from("HMAC verification failed"));
	}

	let mut in_out = encrypted.ciphertext.clone();

	let nonce = aead::Nonce::assume_unique_for_key({
		let Eliminated: [u8; 12] = {
			let Eliminated: &[u8] = &encrypted.nonce;

			Eliminated
		}
		.try_into()
		.map_err(|_| "Invalid nonce length".to_string())?;

		Eliminated
	});

	M!(Channel.encryption_key.open_in_place(
		nonce,

		aead::Aad::empty(),

		&mut in_out
	)
	|> Context("Decryption failed"))?;

	// The tag stays at the end of `in_out`; drop it before parsing.
	let plaintext_len = in_out.len() - AES_256_GCM.tag_len();

	in_out.truncate(plaintext_len);

	let Text = std::str::from_utf8(&in_out)
		.map_err(|Error| format!("Failed to deserialize Message: {Error}"))?;

	let Limit = Hosted::Boundary::Limit::Default();

	Ok({
		let Eliminated: TauriIPCMessage = Deserialize::deserialize(
			Hosted::Boundary::Decode::Fn(Text, &Limit).map_err(|Error| {
				format!("Failed to deserialize Message: {Error}")
			})?,
		)
		.map_err(|Error| format!("Failed to deserialize Message: {Error}"))?;

		Eliminated
	})
}

use ring::aead::{self, AES_256_GCM};
use serde::Deserialize;

use super::super::{
	Security::{
		EncryptedMessage::SecurityEncryptedMessage as EncryptedMessage,
		SecureMessageChannel::SecuritySecureMessageChannel as SecureMessageChannel,
	},
	Server::TauriIPCMessage::ServerTauriIPCMessage as TauriIPCMessage,
};
