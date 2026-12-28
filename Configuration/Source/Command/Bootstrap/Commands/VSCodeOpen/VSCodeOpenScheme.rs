//! # LibraryMountain::Command::Bootstrap::Commands::VSCodeOpen::VSCodeOpenScheme: URI scheme extractor
//!
//! ## Contract
//!
//! - `Fn(&str) -> String`: returns the lowercase scheme of a URI string (text
//!   before the first `:`), or `""` when there is no `:`.
//!
//! ## Limits
//!
//! - Does not validate the scheme characters.

/// Lowercase scheme of a URI string (text before the first `:`).
pub(in crate::Command::Bootstrap::Commands::VSCodeOpen) fn Fn(
	URI:&str,
) -> String {

	URI.splitn(2, ':').next().unwrap_or("").trim().to_lowercase()
}
