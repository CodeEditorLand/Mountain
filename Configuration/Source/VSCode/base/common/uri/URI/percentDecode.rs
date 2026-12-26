//! # LibraryMountain::VSCode::base::common::uri::URI::percentDecode: `%XX` URI-path decoding
//!
//! ## Contract
//!
//! - `Fn(<Input>) -> String`: mirrors VS Code's `percentDecode`
//!   (`uri.ts:758-765`): every maximal run of `%[0-9A-Za-z][0-9A-Za-z]` escapes
//!   is decoded with `decodeURIComponentGraceful` (`uri.ts:746-756`); text
//!   outside such runs is copied verbatim.
//! - `MUST NOT` drop bytes or corrupt valid multi-byte UTF-8 sequences: a run
//!   that decodes to valid UTF-8 is returned decoded (`%C3%BC` -> `ü`).
//! - A run containing a non-hex escape or malformed UTF-8 is split like
//!   `decodeURIComponentGraceful`: the leading three characters are kept
//!   literally and the remainder is retried recursively. A lone `%A0` therefore
//!   stays `%A0`, and `%41%2G` stays `%41%2G` (the whole run is retried from
//!   its first escape).
//! - `HexDigit::Fn(Byte) -> Option<u8>`: maps one ASCII hex digit to its
//!   nibble.
//! - `Surface::Const`: `VSCode/base/common/uri/URI/percentDecode` (upstream
//!   counterpart: `vs/base/common/uri.ts` `percentDecode`, the private helper
//!   used by `URI.parse`).
//!
//! ## Limits
//!
//! - A `%` not followed by two ASCII alphanumerics, or a trailing `%`/`%X`, is
//!   copied verbatim.
//! - Decoding is UTF-8-only, as is `decodeURIComponent`: overlong encodings,
//!   surrogate code points and code points above U+10FFFF stay literal.
//!
//! Because: byte-accurate decoding avoids corrupting non-ASCII paths, and
//! keeping malformed escapes literal preserves file names such as `%A0.txt`
//! across a `toString` -> `parse` round trip.

/// Decode percent-encoded characters in URI paths the way VS Code's
/// `percentDecode` does. Each maximal run of escape-like `%XX` triplets is
/// decoded as UTF-8; on failure the leading triplet stays literal and the rest
/// of the run is retried recursively.
pub fn Fn(Input:&str) -> String {
	let Bytes = Input.as_bytes();

	let mut Output = String::with_capacity(Input.len());

	let mut Last = 0usize;

	let mut I = 0usize;

	while I < Bytes.len() {
		if IsEscapeAt(Bytes, I) {
			Output.push_str(&Input[Last..I]);

			let Start = I;

			while IsEscapeAt(Bytes, I) {
				I += 3;
			}

			Output.push_str(&DecodeGraceful(&Input[Start..I]));

			Last = I;

			continue;
		}

		I += 1;
	}

	Output.push_str(&Input[Last..]);

	Output
}

/// Whether `Bytes[Index..]` starts a `%[0-9A-Za-z][0-9A-Za-z]` triplet.
fn IsEscapeAt(Bytes:&[u8], Index:usize) -> bool {
	Index + 2 < Bytes.len()
		&& Bytes[Index] == b'%'
		&& Bytes[Index + 1].is_ascii_alphanumeric()
		&& Bytes[Index + 2].is_ascii_alphanumeric()
}

/// `decodeURIComponentGraceful`: decode `Run` as UTF-8; if that fails, keep
/// its first three characters and retry the remainder.
fn DecodeGraceful(Run:&str) -> String {
	if let Some(Decoded) = DecodeWhole(Run) {
		return Decoded;
	}

	if Run.len() > 3 {
		let mut Result = String::with_capacity(Run.len());

		Result.push_str(&Run[..3]);

		Result.push_str(&DecodeGraceful(&Run[3..]));

		return Result;
	}

	Run.to_string()
}

/// `decodeURIComponent(Run)` for an escape-only run: `None` when an escape is
/// not hex or the decoded bytes are not valid UTF-8.
fn DecodeWhole(Run:&str) -> Option<String> {
	let Bytes = Run.as_bytes();

	if Bytes.len() % 3 != 0 {
		return None;
	}

	let mut Decoded:Vec<u8> = Vec::with_capacity(Bytes.len() / 3);

	let mut I = 0;

	while I < Bytes.len() {
		if Bytes[I] != b'%' {
			return None;
		}

		let High = HexDigit::Fn(Bytes[I + 1])?;

		let Low = HexDigit::Fn(Bytes[I + 2])?;

		Decoded.push(High * 16 + Low);

		I += 3;
	}

	String::from_utf8(Decoded).ok()
}

/// ASCII hex-digit mapping helper.
#[path = "percentDecode/HexDigit.rs"]
pub mod HexDigit;

/// Surface id constant.
#[path = "percentDecode/Surface.rs"]
pub mod Surface;

#[cfg(test)]
#[path = "percentDecode/Test.rs"]
mod Test;
