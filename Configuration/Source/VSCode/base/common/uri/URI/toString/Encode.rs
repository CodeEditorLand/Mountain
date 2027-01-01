//! # LibraryMountain::VSCode::base::common::uri::URI::toString::Encode: component percent-encoder

/// Encodes one URI component like VS Code's `encodeURIComponentFast`.
///
/// Delegates the single VS Code-compatible table to
/// `Hosted::URL::PercentEncode::Fn_With`: when `SkipEncoding` is true only `?`
/// and `#` are escaped (`encodeURIComponentMinimal`); otherwise `IsPath` keeps
/// `/` literal and `IsAuthority` keeps `[`, `]` and `:` literal.
pub(super) fn Fn(
	Text: &str,

	IsPath: bool,

	IsAuthority: bool,

	SkipEncoding: bool,
) -> String {
	Hosted::URL::PercentEncode::Fn_With(Text, IsPath, IsAuthority, SkipEncoding)
}
