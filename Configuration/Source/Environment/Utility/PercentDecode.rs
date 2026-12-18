//! # Mountain::Environment::Utility::PercentDecode
//!
//! ## What this is
//!
//! Single owner of `%XX` decoding for `file://` URI paths: `Fn` accumulates
//! raw decoded bytes and validates them as UTF-8, falling back to lossy
//! conversion for malformed sequences; private `HexDigit` maps one hex byte
//! to its nibble.
//!
//! ## Why it exists
//!
//! Three copies of this decoder existed (`WorkspaceProvider`, `TextEdit`,
//! `PathExtraction`); the two `Byte as char` copies corrupted non-ASCII paths
//! (accented names, CJK) into private-use codepoints and caused silent ENOENTs
//! on every file op. One byte-accurate owner serves all callers.
//!
//! ## What it refuses
//!
//! - Malformed `%XX` sequences: passed through verbatim, never dropped.

/// Decode percent-encoded characters in URI paths, handling multi-byte UTF-8
/// sequences correctly. Accumulates raw decoded bytes then validates as UTF-8,
/// falling back to lossy conversion for malformed sequences.
pub fn Fn(Input:&str) -> String {
	let mut DecodedBytes:Vec<u8> = Vec::with_capacity(Input.len());

	let Bytes = Input.as_bytes();

	let mut I = 0;

	while I < Bytes.len() {
		if Bytes[I] == b'%' && I + 2 < Bytes.len() {
			let High = HexDigit(Bytes[I + 1]);

			let Low = HexDigit(Bytes[I + 2]);

			match (High, Low) {
				(Some(H), Some(L)) => {
					DecodedBytes.push(H * 16 + L);

					I += 3;

					continue;
				},

				_ => {},
			}
		}

		DecodedBytes.push(Bytes[I]);

		I += 1;
	}

	String::from_utf8(DecodedBytes).unwrap_or_else(|Error| {
		String::from_utf8_lossy(Error.as_bytes()).into_owned()
	})
}

fn HexDigit(Byte:u8) -> Option<u8> {
	match Byte {
		b'0'..=b'9' => Some(Byte - b'0'),

		b'a'..=b'f' => Some(Byte - b'a' + 10),

		b'A'..=b'F' => Some(Byte - b'A' + 10),

		_ => None,
	}
}
