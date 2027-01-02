//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::SendCompressedBatch: gzips `messages` at level 6 and sends them as a base64 `compressed_batch` message on `channel`

impl ServerTauriIPCServer {
	/// Gzips `messages` at level 6 and sends them as a base64
	/// `compressed_batch` message on `channel`.
	///
	/// # Errors
	/// Returns a string error when compression, serialization or the send
	/// fails.
	pub async fn SendCompressedBatch(
		&self,

		channel: &str,

		messages: Vec<TauriIPCMessage>,
	) -> Result<(), String> {
		// Configure compressor with balanced settings: level 6 (good
		// compression/speed tradeoff) and batch size 10 (aggregate
		// small messages for efficiency)
		let compressor = MessageCompressor::new(6, 10);

		let compressed_data = M!(compressor.CompressMessages(messages)
			|> Context("Failed to compress batch"))?;

		let batch_message = TauriIPCMessage {
			channel: "compressed_batch".to_string(),

			data: serde_json::Value::String(
				general_purpose::STANDARD.encode(&compressed_data),
			),

			sender: Some("mountain".to_string()),

			timestamp: Hosted::Time::Now_Millis::Fn(),
		};

		self.send(
			channel,
			M!(serde_json::to_value(batch_message)
			|> Context("Failed to serialize batch"))?,
		)
		.await
	}
}

use super::*;
