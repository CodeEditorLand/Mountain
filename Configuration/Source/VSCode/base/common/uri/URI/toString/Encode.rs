//! # LibraryMountain::VSCode::base::common::uri::URI::toString::Encode: component percent-encoder

/// Encodes one URI component like VS Code's `encodeURIComponentFast`.
///
/// When `SkipEncoding` is true only `?` and `#` are escaped, matching
/// `encodeURIComponentMinimal`. `IsPath` keeps `/` literal and `IsAuthority`
/// keeps `[`, `]` and `:` literal in fast mode.
pub(super) fn Fn(
	Text:&str,

	IsPath:bool,

	IsAuthority:bool,

	SkipEncoding:bool,
) -> String {
	if SkipEncoding {
		return Minimal::Fn(Text);
	}

	if IsPath
		&& !Text.chars().any(|Character| {
			!(Character.is_ascii_alphanumeric()
				|| matches!(Character, '-' | '.' | '_' | '~' | '/'))
		}) {
		return Text.to_string();
	}

	let mut Encoded = String::with_capacity(Text.len());

	for Character in Text.chars() {
		let Unreserved = Character.is_ascii_alphanumeric()
			|| matches!(Character, '-' | '.' | '_' | '~')
			|| (IsPath && Character == '/')
			|| (IsAuthority && matches!(Character, '[' | ']' | ':'));

		if Unreserved {
			Encoded.push(Character);

			continue;
		}

		if let Some(Escape) = Reserved(Character) {
			Encoded.push_str(Escape);

			continue;
		}

		let mut Buffer = [0u8; 4];

		for Byte in Character.encode_utf8(&mut Buffer).as_bytes() {
			Encoded.push('%');

			Encoded.push(Hex(*Byte >> 4));

			Encoded.push(Hex(*Byte & 0x0F));
		}
	}

	Encoded
}

/// RFC 3986 reserved-character escape table (`encodeTable`).
fn Reserved(Character:char) -> Option<&'static str> {
	match Character {
		':' => Some("%3A"),

		'/' => Some("%2F"),

		'?' => Some("%3F"),

		'#' => Some("%23"),

		'[' => Some("%5B"),

		']' => Some("%5D"),

		'@' => Some("%40"),

		'!' => Some("%21"),

		'$' => Some("%24"),

		'&' => Some("%26"),

		'\'' => Some("%27"),

		'(' => Some("%28"),

		')' => Some("%29"),

		'*' => Some("%2A"),

		'+' => Some("%2B"),

		',' => Some("%2C"),

		';' => Some("%3B"),

		'=' => Some("%3D"),

		' ' => Some("%20"),

		_ => None,
	}
}

/// Upper-case hex digit for one nibble.
fn Hex(Nibble:u8) -> char {
	({
		let Eliminated:&[u8; 16] = b"0123456789ABCDEF";

		Eliminated
	})[(Nibble & 0x0F) as usize] as char
}

/// `encodeURIComponentMinimal`: escape only `?` and `#`.
mod Minimal {
	pub(super) fn Fn(Text:&str) -> String {
		let Start = match Text
			.find(|Character:char| Character == '?' || Character == '#')
		{
			Some(Index) => Index,

			None => return Text.to_string(),
		};

		let mut Encoded = String::with_capacity(Text.len() + 4);

		Encoded.push_str(&Text[..Start]);

		for Character in Text[Start..].chars() {
			match Character {
				'?' => Encoded.push_str("%3F"),

				'#' => Encoded.push_str("%23"),

				_ => Encoded.push(Character),
			}
		}

		Encoded
	}
}
