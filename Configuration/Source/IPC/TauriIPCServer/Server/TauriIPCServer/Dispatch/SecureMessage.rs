impl Struct {

	/// Deserialises an encrypted message, decrypts it on a fresh
	/// `SecureMessageChannel` and dispatches it.
	///
	/// # Errors
	/// Returns a string error when deserialization, channel creation,
	/// decryption or dispatch fails.
	pub async fn SecureMessage(
		&self,

		encrypted_data:serde_json::Value,
	) -> Result<(), String> {
		let encrypted_message:EncryptedMessage = M!(serde_json::from_value(encrypted_data)
				|> Context("Failed to deserialize encrypted Message"))?;

		let secure_channel = M!(SecureMessageChannel::new()
			|> Context("Failed to create secure channel"))?;

		self.IncomingMessage(
			M!(secure_channel.DecryptMessage(&encrypted_message)
			|> Context("Failed to decrypt Message"))?,
		)
		.await
	}
}

use super::*;
