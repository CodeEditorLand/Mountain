//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::CompressedBatch: decodes a base64 `compressed_batch` payload and dispatches each message it contains

impl ServerTauriIPCServer {
	/// Decodes a base64 `compressed_batch` payload and dispatches each message
	/// it contains.
	///
	/// # Errors
	/// Returns a string error when the payload is not a string, base64 or
	/// gunzip fails, or dispatch fails.
	pub async fn CompressedBatch(
		&self,

		Message: TauriIPCMessage,
	) -> Result<(), String> {
		let compressed_data_base64 = Message
			.data
			.as_str()
			.ok_or("Compressed batch data must be a string")?;

		let compressed_data = M!(general_purpose::STANDARD
			.decode(compressed_data_base64)
			|> Context("Failed to decode base64"))?;

		let compressor = MessageCompressor::new(6, 10);

		let messages = M!(compressor.DecompressMessages(&compressed_data)
			|> Context("Failed to decompress batch"))?;

		// Process each Message in the batch
		for Message in messages {
			self.IncomingMessage(Message).await?;
		}

		Ok(())
	}
}

use super::*;
