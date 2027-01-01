//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Documents::URI::ParsedURI: URI parser with labelled errors
//!
//! ## Contract
//!
//! - `Fn(&str, &str) -> Result<URL, String>`: parses `Text` as a URI, returning
//!   the labelled error string on failure.
//!
//! ## Limits
//!
//! - Does not resolve or create target documents.

/// Parses `Text` as a URI, returning the labelled error string on failure.
pub(in super::super) fn Fn(Text: &str, Label: &str) -> Result<Url, String> {
	Url::parse(Text).map_err(|Error| {
		format!("{}: invalid URI '{}': {}", Label, Text, Error)
	})
}

use url::Url;
