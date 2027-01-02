//! # LibraryMountain::IPC::TauriIPCServer::Compression::MessageCompressor::DecompressMessages: decompresses gzip data back into IPC messages

impl CompressionMessageCompressor {
	/// Decompresses gzip data back into IPC messages.
	///
	/// # Errors
	/// Returns a string error when gunzip decoding or JSON deserialization
	/// fails.
	///
	/// The decompressed bytes decode through `Hosted::Boundary::Decode::Fn`
	/// with the shared default bounds before deserialising into the message
	/// list; non-UTF-8, malformed and boundary-rejected payloads keep the
	/// `"Failed to deserialize messages: <cause>"` prefix.
	pub fn DecompressMessages(
		&self,

		CompressedData: &[u8],
	) -> Result<Vec<TauriIPCMessage>, String> {
		let mut decoder = GzDecoder::new(CompressedData);

		let mut DecompressedData = Vec::new();

		M!(decoder
			.read_to_end(&mut DecompressedData)
			|> Context("Failed to decompress data"))?;

		let Text = std::str::from_utf8(&DecompressedData).map_err(|Error| {
			format!("Failed to deserialize messages: {Error}")
		})?;

		let Limit = Hosted::Boundary::Limit::Default();

		Ok({
			let Eliminated: Vec<TauriIPCMessage> = Deserialize::deserialize(
				Hosted::Boundary::Decode::Fn(Text, &Limit).map_err(
					|Error| format!("Failed to deserialize messages: {Error}"),
				)?,
			)
			.map_err(|Error| {
				format!("Failed to deserialize messages: {Error}")
			})?;

			Eliminated
		})
	}
}

use serde::Deserialize;

use super::*;
