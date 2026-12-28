//! # LibraryMountain::VSCode::base::common::uri::URI::percentDecode::HexDigit: ASCII hex nibble

/// Maps one ASCII hex digit to its nibble, or `None` for a non-hex byte.
pub(super) fn Fn(Byte:u8) -> Option<u8> {

	match Byte {
		b'0'..=b'9' => Some(Byte - b'0'),

		b'a'..=b'f' => Some(Byte - b'a' + 10),

		b'A'..=b'F' => Some(Byte - b'A' + 10),

		_ => None,
	}
}
