//! # LibraryMountain::Binary::Host::DeepLink::Parse::Classify: classify one token
//!
//! ## Contract
//!
//! - `Fn(<Token>) -> Option<Target::Enum>`: classifies a token as `URI` when
//!   `IsURI` holds, as an absolutised `Path` when `LooksLikePath` holds, or
//!   `None` otherwise.
//!
//! ## Limits
//!
//! - Relative paths resolve against the process CWD; no existence validation.

/// Classifies one positional token as a target, absolutising relative paths.
pub(in super::super) fn Fn(Token:&str) -> Option<Target> {

	if Token.is_empty() {
		return None;
	}

	if IsURI::Fn(Token) {
		return Some(Target::URI(Token.to_string()));
	}

	if !LooksLikePath::Fn(Token) {
		return None;
	}

	let Raw = PathBuf::from(Token);

	Some(Target::Path(if Raw.is_absolute() {
		Raw
	} else {
		std::env::current_dir().map(|CWD| CWD.join(&Raw)).unwrap_or(Raw)
	}))
}

use std::path::PathBuf;

use super::{
	super::Paths::{IsURI, LooksLikePath},
	Target::Enum as Target,
};
