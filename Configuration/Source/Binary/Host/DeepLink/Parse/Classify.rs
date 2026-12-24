//! # LibraryMountain::Binary::Host::DeepLink::Parse::Classify: classify one token
//!
//! ## Contract
//!
//! - `Fn(<Token>) -> Option<Target::Enum>`: classifies a token as `Uri` when
//!   `IsUri` holds, as an absolutised `Path` when `LooksLikePath` holds, or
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

	if IsUri::Fn(Token) {
		return Some(Target::Uri(Token.to_string()));
	}

	if !LooksLikePath::Fn(Token) {
		return None;
	}

	let Raw = PathBuf::from(Token);

	let Path = if Raw.is_absolute() {
		Raw
	} else {
		std::env::current_dir().map(|Cwd| Cwd.join(&Raw)).unwrap_or(Raw)
	};

	Some(Target::Path(Path))
}

use std::path::PathBuf;

use super::super::Paths::IsUri;
use super::super::Paths::LooksLikePath;
use super::Target::Enum as Target;
