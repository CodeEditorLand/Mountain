//! # LibraryMountain::Binary::Host::DeepLink::Parse::AbsolutizeValue: absolutise one token
//!
//! ## Contract
//!
//! - `Fn(<Token>, <CWD>) -> String`: returns URIs, absolute paths and
//!   non-path-shaped tokens unchanged; joins relative path-shaped tokens onto
//!   `CWD` when known.
//!
//! ## Limits
//!
//! - Does not check that the resulting path exists.

/// Absolutises one token when it is a relative, path-shaped value.
pub(in super::super) fn Fn(Token: &str, CWD: Option<&Path>) -> String {
	if IsURI::Fn(Token) {
		return Token.to_string();
	}

	let Raw = Path::new(Token);

	if Raw.is_absolute() || !LooksLikePath::Fn(Token) {
		return Token.to_string();
	}

	match CWD {
		Some(CWD) => CWD.join(Raw).to_string_lossy().into_owned(),

		None => Token.to_string(),
	}
}

use std::path::Path;

use super::{IsURI, LooksLikePath};
