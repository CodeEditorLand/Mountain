//! # LibraryMountain::VSCode::base::common::uri::URI::percentDecode: `%XX` URI-path decoding
//!
//! ## Contract
//!
//! - `Fn(<Input>) -> String`: mirrors VS Code's `percentDecode`
//!   (`uri.ts:758-765`): every maximal run of `%[0-9A-Za-z][0-9A-Za-z]` escapes
//!   is decoded with `decodeURIComponentGraceful` (`uri.ts:746-756`); text
//!   outside such runs is copied verbatim.
//! - Delegates the single implementation to `Hosted::URL::PercentDecode::Fn`,
//!   so Mountain, Rest and every other consumer share one VS Code-compatible
//!   decoder.
//! - `MUST NOT` drop bytes or corrupt valid multi-byte UTF-8 sequences: a run
//!   that decodes to valid UTF-8 is returned decoded (`%C3%BC` -> `ü`).
//! - A run containing a non-hex escape or malformed UTF-8 is split like
//!   `decodeURIComponentGraceful`: the leading three characters are kept
//!   literally and the remainder is retried. A lone `%A0` therefore stays
//!   `%A0`, and `%41%2G` stays `%41%2G`.
//! - `HexDigit::Fn(Byte) -> Option<u8>`: maps one ASCII hex digit to its nibble
//!   (kept for surface compatibility; decoding itself lives in Hosted).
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
/// `percentDecode` does, through the shared `Hosted::URL::PercentDecode`.
pub fn Fn(Input: &str) -> String { Hosted::URL::PercentDecode::Fn(Input) }

/// ASCII hex-digit mapping helper.
#[path = "percentDecode/HexDigit.rs"]
pub mod HexDigit;

/// Surface id constant.
#[path = "percentDecode/Surface.rs"]
pub mod Surface;

#[cfg(test)]
#[path = "percentDecode/Test.rs"]
mod Test;
