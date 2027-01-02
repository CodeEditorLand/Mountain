//! # LibraryMountain::IPC::TauriIPCServer::Compression::MessageCompressor::CompressMessages: serialises `Messages` as JSON and gzips the result, adding both byte counts to the `CompressionRatio` counters

impl CompressionMessageCompressor {
	/// Serialises `Messages` as JSON and gzips the result, adding both byte
	/// counts to the `CompressionRatio` counters.
	///
	/// # Errors
	/// Returns a string error when serialization or gzip encoding fails.
	pub fn CompressMessages(
		&self,

		Messages: Vec<TauriIPCMessage>,
	) -> Result<Vec<u8>, String> {
		let SerializedMessages = M!(serde_json::to_vec(&Messages)
			|> Context("Failed to serialize messages"))?;

		let mut encoder =
			GzEncoder::new(Vec::new(), Compression::new(self.CompressionLevel));

		M!(encoder
			.write_all(&SerializedMessages)
			|> Context("Failed to compress messages"))?;

		let Compressed =
			M!(encoder.finish() |> Context("Failed to finish compression"))?;

		UNCOMPRESSED_BYTES
			.fetch_add(SerializedMessages.len() as u64, Ordering::Relaxed);

		COMPRESSED_BYTES.fetch_add(Compressed.len() as u64, Ordering::Relaxed);

		Ok(Compressed)
	}
}

use super::*;
