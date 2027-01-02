//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::SendSecure: encrypts a message on a fresh `SecureMessageChannel` and sends it on `secure_message`

impl ServerTauriIPCServer {
	/// Encrypts a message on a fresh `SecureMessageChannel` and sends it on
	/// `secure_message`.
	///
	/// # Errors
	/// Returns a string error when channel creation, encryption, serialization
	/// or the send fails.
	pub async fn SendSecure(
		&self,

		channel: &str,

		data: serde_json::Value,
	) -> Result<(), String> {
		let secure_channel = M!(SecureMessageChannel::new()
			|> Context("Failed to create secure channel"))?;

		let Message = TauriIPCMessage {
			channel: channel.to_string(),

			data,

			sender: Some("mountain".to_string()),

			timestamp: Hosted::Time::Now_Millis::Fn(),
		};

		let encrypted_message = M!(secure_channel.EncryptMessage(&Message)
			|> Context("Failed to encrypt Message"))?;

		self.send(
			"secure_message",
			M!(serde_json::to_value(encrypted_message)
			|> Context("Failed to serialize encrypted Message"))?,
		)
		.await
	}
}

use super::*;
