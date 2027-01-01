//! # LibraryMountain::IPC::ChannelServer::Contract::FrameBatch: compact batched frame codec
//!
//! ## Contract
//!
//! - `Encode(Frames: &[Vec<u8>]) -> Result<String, String>`: concatenates
//!   `[length: u32 big-endian][frame bytes]` for every frame in order and
//!   encodes the result as standard padded RFC 4648 base64.
//! - `Decode(Text: &str) -> Result<Vec<Vec<u8>>, String>`: the exact inverse;
//!   rejects invalid base64, a truncated length header, a length past the
//!   buffer, a zero-length frame, more than `TAURI_COALESCE_MAX_ITEMS` frames
//!   and more than `TAURI_COALESCE_MAX_BYTES` decoded bytes with an explicit
//!   error string.
//! - `MUST` preserve frame order and boundaries byte-for-byte (mechanism:
//!   big-endian length prefix per frame, sequential push).
//!
//! ## Limits
//!
//! - The item and byte bounds are the authored Common Transport Policy limits
//!   (`TAURI_COALESCE_MAX_ITEMS`, `TAURI_COALESCE_MAX_BYTES`), the same bounds
//!   Wind enforces before invoking `MountainChannelFrame`.
//! - `Encode` does not apply the byte bound: replies are produced from
//!   already-accepted request frames and a single handler reply may
//!   legitimately exceed one request batch's byte budget; only the `u32` length
//!   header is checked.

/// Length of one big-endian `u32` frame length prefix.
const HeaderBytes: usize =
	Common::Generated::TransportPolicy::LENGTH_PREFIX_HEADER_BYTES;

/// Maximum frames in one batch.
const MaxItems: usize =
	Common::Generated::TransportPolicy::TAURI_COALESCE_MAX_ITEMS;

/// Maximum decoded batch bytes accepted from the renderer.
const MaxBytes: usize =
	Common::Generated::TransportPolicy::TAURI_COALESCE_MAX_BYTES;

/// Encodes ordered frames as base64 of length-prefixed concatenated bytes.
///
/// # Errors
///
/// Returns a string error when one frame is longer than a `u32` length header
/// can address.
pub fn Encode(Frames: &[Vec<u8>]) -> Result<String, String> {
	let mut Bytes: Vec<u8> = Vec::new();

	for Frame in Frames {
		let Length = u32::try_from(Frame.len()).map_err(|_| {
			"MountainChannelFrame reply frame exceeds the u32 length header"
				.to_string()
		})?;

		Bytes.extend_from_slice(&Length.to_be_bytes());

		Bytes.extend_from_slice(Frame);
	}

	Ok(STANDARD.encode(Bytes))
}

/// Decodes base64 length-prefixed concatenated frames in arrival order.
///
/// # Errors
///
/// Returns a string error for invalid base64, a batch over the Transport
/// Policy item/byte bounds, a truncated length header, a length past the end
/// of the buffer or a zero-length frame.
pub fn Decode(Text: &str) -> Result<Vec<Vec<u8>>, String> {
	// Standard base64 rejects whitespace, so the encoded text is at most
	// `4 * ceil(MaxBytes / 3)` bytes; reject before allocating the decoded
	// buffer for a payload that can never fit the byte budget.
	let MaxEncoded = MaxBytes.saturating_add(2) / 3 * 4;

	if Text.len() > MaxEncoded {
		return Err(format!(
			"MountainChannelFrame batch exceeds the {MaxBytes} byte Transport Policy limit"
		));
	}

	let Bytes = STANDARD.decode(Text).map_err(|Error| {
		format!("MountainChannelFrame batch is not valid base64: {Error}")
	})?;

	if Bytes.len() > MaxBytes {
		return Err(format!(
			"MountainChannelFrame batch exceeds the {MaxBytes} byte Transport Policy limit"
		));
	}

	let mut Frames: Vec<Vec<u8>> = Vec::new();

	let mut Offset = 0usize;

	while Offset < Bytes.len() {
		if Bytes.len() - Offset < HeaderBytes {
			return Err(
				"MountainChannelFrame batch has a truncated frame length header"
					.to_string(),
			);
		}

		let mut Header = [0u8; HeaderBytes];

		Header.copy_from_slice(&Bytes[Offset..Offset + HeaderBytes]);

		let Length = u32::from_be_bytes(Header) as usize;

		Offset += HeaderBytes;

		if Length == 0 {
			return Err("MountainChannelFrame batch contains an empty frame"
				.to_string());
		}

		if Bytes.len() - Offset < Length {
			return Err(
				"MountainChannelFrame batch frame length runs past the buffer"
					.to_string(),
			);
		}

		if Frames.len() >= MaxItems {
			return Err(format!(
				"MountainChannelFrame batch exceeds the {MaxItems} frame Transport Policy limit"
			));
		}

		Frames.push(Bytes[Offset..Offset + Length].to_vec());

		Offset += Length;
	}

	Ok(Frames)
}

use base64::{Engine as _, engine::general_purpose::STANDARD};
