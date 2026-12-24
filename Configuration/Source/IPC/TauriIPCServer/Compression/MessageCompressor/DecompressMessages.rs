impl Struct {

	/// Decompresses gzip data back into IPC messages.
	///
	/// # Errors
	/// Returns a string error when gunzip decoding or JSON deserialization
	/// fails.
	pub fn DecompressMessages(
		&self,

		CompressedData:&[u8],
	) -> Result<Vec<TauriIPCMessage>, String> {
		let mut decoder = GzDecoder::new(CompressedData);

		let mut DecompressedData = Vec::new();

		M!(decoder
			.read_to_end(&mut DecompressedData)
			|> Context("Failed to decompress data"))?;

		M!(serde_json::from_slice(&DecompressedData)
			|> Context("Failed to deserialize messages"))
	}
}

use super::*;
