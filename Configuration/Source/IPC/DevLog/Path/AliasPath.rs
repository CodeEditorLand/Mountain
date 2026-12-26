//! # LibraryMountain::IPC::DevLog::Path::AliasPath: `$APP` path compression
//!
//! ## Contract
//!
//! - `Fn(Input) -> String`: replaces every occurrence of `AppDataPrefix::Fn()`
//!   in `Input` with `$APP`.
//! - `MUST` return `Input` unchanged when `AppDataPrefix::Fn()` is `None`.
//!
//! ## Limits
//!
//! - Pure string substitution: it does not verify that `Input` is a path and
//!   does not resolve or normalise it.

/// Rewrite the known app-data prefix to `$APP`; pass through when unknown.
pub fn Fn(Input:&str) -> String {

	match AppDataPrefix::Fn() {
		Some(Prefix) => Input.replace(Prefix, "$APP"),

		None => Input.to_string(),
	}
}

use crate::IPC::DevLog::Path::AppDataPrefix;
