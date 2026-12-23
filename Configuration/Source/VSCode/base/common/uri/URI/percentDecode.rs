//! # LibraryMountain::VSCode::base::common::uri::URI::percentDecode: `%XX` URI-path decoding
//!
//! ## Contract
//!
//! - `Fn(<Input>) -> String`: decodes valid `%XX` sequences (hex
//!   case-insensitive) into raw bytes and returns UTF-8, falling back to lossy
//!   conversion for invalid UTF-8.
//! - `MUST NOT` drop bytes or corrupt multi-byte UTF-8 sequences.
//! - Refuses malformed `%XX` sequences by passing them through verbatim
//!   (mechanism: `match` on the `HexDigit` `Option`).
//! - `SURFACE`: `VSCode/base/common/uri/URI/percentDecode` (upstream
//!   counterpart: `vs/base/common/uri.ts` `percentDecode`, the private helper
//!   used by `URI.parse`).
//!
//! ## Limits
//!
//! - Lossy fallback replaces invalid UTF-8 bytes with U+FFFD.
//! - A trailing `%` or `%X` with fewer than two following bytes is passed
//!   through verbatim.
//!
//! Because: byte-accurate decoding avoids corrupting non-ASCII paths.

/// Surface id of this module in the `VSCode/<module-path>/<Symbol>/<member>`
/// grammar.
pub const SURFACE:&str = "VSCode/base/common/uri/URI/percentDecode";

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

			match (High, HexDigit(Bytes[I + 2])) {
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

/// Maps one ASCII hex digit to its nibble, or `None` for a non-hex byte.
fn HexDigit(Byte:u8) -> Option<u8> {
	match Byte {
		b'0'..=b'9' => Some(Byte - b'0'),

		b'a'..=b'f' => Some(Byte - b'a' + 10),

		b'A'..=b'F' => Some(Byte - b'A' + 10),

		_ => None,
	}
}
