//! # LibraryMountain::Command::SourceControlManagement::Support::Porcelain::Unquote: git path unquoting
//!
//! ## Contract
//!
//! - `Fn(&str) -> String`: unquotes one git C-style quoted path, decoding
//!   backslash escapes and octal byte sequences; an unquoted or malformed path
//!   is returned unchanged.
//!
//! ## Limits
//!
//! - Malformed quoted paths (no closing quote) are returned with their quotes
//!   intact rather than refused.

/// Unquotes one git C-style quoted path, decoding backslash escapes and octal
/// byte sequences; an unquoted or malformed path is returned unchanged.
pub(in crate::Command::SourceControlManagement) fn Fn(Path: &str) -> String {
	let Some(Inner) =
		Path.strip_prefix('"').and_then(|Rest| Rest.strip_suffix('"'))
	else {
		return Path.to_string();
	};

	let mut Bytes: Vec<u8> = Vec::with_capacity(Inner.len());

	let mut Chars = Inner.chars().peekable();

	while let Some(Char) = Chars.next() {
		if Char != '\\' {
			let mut Buffer = [0u8; 4];

			Bytes.extend_from_slice(Char.encode_utf8(&mut Buffer).as_bytes());

			continue;
		}

		match Chars.next() {
			Some('a') => Bytes.push(0x07),

			Some('b') => Bytes.push(0x08),

			Some('t') => Bytes.push(b'\t'),

			Some('n') => Bytes.push(b'\n'),

			Some('v') => Bytes.push(0x0B),

			Some('f') => Bytes.push(0x0C),

			Some('r') => Bytes.push(b'\r'),

			Some('"') => Bytes.push(b'"'),

			Some('\\') => Bytes.push(b'\\'),

			Some(First) if First.is_digit(8) => {
				let mut Value = First.to_digit(8).unwrap_or(0);

				for _ in 0..2 {
					match Chars.peek().and_then(|Next| Next.to_digit(8)) {
						Some(Digit) => {
							Value = Value * 8 + Digit;

							Chars.next();
						},

						None => break,
					}
				}

				Bytes.push((Value & 0xFF) as u8);
			},

			Some(Other) => {
				let mut Buffer = [0u8; 4];

				Bytes.extend_from_slice(
					Other.encode_utf8(&mut Buffer).as_bytes(),
				);
			},

			None => Bytes.push(b'\\'),
		}
	}

	String::from_utf8_lossy(&Bytes).into_owned()
}
