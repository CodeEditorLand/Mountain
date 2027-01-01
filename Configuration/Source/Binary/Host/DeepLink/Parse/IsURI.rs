//! # LibraryMountain::Binary::Host::DeepLink::Parse::IsURI: URI predicate
//!
//! ## Contract
//!
//! - `Fn(<Token>) -> bool`: true when the token carries a `scheme://` prefix
//!   whose scheme passes `Common::URI::Scheme::Validate::SchemeSyntax`.
//!
//! ## Limits
//!
//! - Windows drive paths (`C:\...`) are not URIs because the check requires
//!   `://`.

/// Whether `Token` carries a `scheme://` prefix with a valid scheme name.
pub(in super::super) fn Fn(Token:&str) -> bool {

	let Some(Pos) = Token.find("://") else {
		return false;
	};

	if Pos == 0 {
		return false;
	}

	Common::URI::Scheme::Validate::SchemeSyntax(&Token[..Pos])
}
