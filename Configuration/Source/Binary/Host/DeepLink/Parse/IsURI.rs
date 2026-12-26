//! # LibraryMountain::Binary::Host::DeepLink::Parse::IsURI: URI predicate
//!
//! ## Contract
//!
//! - `Fn(<Token>) -> bool`: true when the token carries a `scheme://` prefix
//!   whose scheme starts with an ASCII letter and continues with ASCII
//!   alphanumerics or `+`, `-`, `.`.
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

	let Scheme = &Token[..Pos];

	let mut Chars = Scheme.chars();

	match Chars.next() {
		Some(First) if First.is_ascii_alphabetic() => {},

		_ => return false,
	}

	Chars.all(|Each| {
		Each.is_ascii_alphanumeric() || matches!(Each, '+' | '-' | '.')
	})
}
