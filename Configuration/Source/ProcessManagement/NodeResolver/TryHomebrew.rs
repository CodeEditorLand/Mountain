//! # Mountain::ProcessManagement::NodeResolver::TryHomebrew: Homebrew Node probe
//!
//! ## Contract
//!
//! - `Fn() -> Option<ResolvedNode::Struct>`: checks `/opt/homebrew/bin/node`,
//!   `/usr/local/bin/node` and `/home/linuxbrew/.linuxbrew/bin/node` in order
//!   and returns the first existing one with `NodeSource::Homebrew`.
//! - Refuses when none exists by returning `None` (mechanism: `exists()`).
//!
//! ## Limits
//!
//! - Does not query `brew` or consider custom Homebrew prefixes.

use std::path::PathBuf;

use crate::ProcessManagement::NodeResolver::{NodeSource, ResolvedNode};

/// Returns the first existing Homebrew Node binary.
pub fn Fn() -> Option<ResolvedNode::Struct> {

	for Candidate in [
		"/opt/homebrew/bin/node",

		"/usr/local/bin/node",

		"/home/linuxbrew/.linuxbrew/bin/node",
	] {
		let Path = PathBuf::from(Candidate);

		if Path.exists() {
			return Some(ResolvedNode::Struct {
				Path,
				Source:NodeSource::Enum::Homebrew,
			});
		}
	}

	None
}
