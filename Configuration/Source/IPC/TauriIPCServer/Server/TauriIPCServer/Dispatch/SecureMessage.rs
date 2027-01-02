//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::SecureMessage: deserialises an encrypted message, decrypts it on a fresh `SecureMessageChannel` and dispatches it

impl ServerTauriIPCServer {
	/// Deserialises an encrypted message, decrypts it on a fresh
	/// `SecureMessageChannel` and dispatches it.
	///
	/// # Errors
	/// Returns a string error when deserialization, channel creation,
	/// decryption or dispatch fails.
	///
	/// The encrypted envelope value is checked through
	/// `Hosted::Boundary::Check::Fn` with the shared default bounds before
	/// deserialising into `EncryptedMessage`; boundary-rejected and
	/// shape-mismatched envelopes keep the `"Failed to deserialize encrypted
	/// Message: <cause>"` prefix.
	pub async fn SecureMessage(
		&self,

		encrypted_data: serde_json::Value,
	) -> Result<(), String> {
		Hosted::Boundary::Check::Fn(
			&encrypted_data,
			&Hosted::Boundary::Limit::Default(),
		)
		.map_err(|Error| {
			format!("Failed to deserialize encrypted Message: {Error}")
		})?;

		let encrypted_message: EncryptedMessage =
			Deserialize::deserialize(encrypted_data).map_err(|Error| {
				format!("Failed to deserialize encrypted Message: {Error}")
			})?;

		let secure_channel = M!(SecureMessageChannel::new()
			|> Context("Failed to create secure channel"))?;

		self.IncomingMessage(
			M!(secure_channel.DecryptMessage(&encrypted_message)
			|> Context("Failed to decrypt Message"))?,
		)
		.await
	}
}

use serde::Deserialize;

use super::*;
