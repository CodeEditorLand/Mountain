//! # LibraryMountain::IPC::DevLog::IsEnabled: `Trace` tag selection
//!
//! ## Contract
//!
//! - `EnabledTags() -> &'static Vec<String>`: parses the `Trace` environment
//!   variable once into a comma-separated, trimmed, lowercase list; an unset
//!   variable yields an empty list.
//! - `Fn(Tag) -> bool`: `true` when `Tag` matches an entry, when `all` is
//!   listed, or when `short` is listed and `Tag` is not in
//!   `ShortModeMutedTags`; otherwise `false`.
//! - `MUST` cache the parsed tag list in `TagCache` for the process lifetime.
//! - `MUST` read the variable name from `Common::Probe::Diagnostics`; this
//!   module never re-types the `Trace` literal.
//!
//! ## Limits
//!
//! - Changes to `Trace` after the first call are ignored.
//! - Matching is exact lowercase string equality; there is no prefix or glob
//!   support.
//! - An unset or empty `Trace` disables every tag.

use std::sync::OnceLock;


use Common::Probe::Diagnostics;




/// Whether `Tag` is selected by the cached `Trace` rules.
pub fn Fn(Tag:&str) -> bool {
	let Tags = EnabledTags::Fn();

	if Tags.is_empty() {
		return false;
	}

	let Lower = Tag.to_lowercase();

	if Tags.iter().any(|T| T == Lower.as_str()) {
		return true;
	}

	if Tags.iter().any(|T| T == "all") {
		return true;
	}

	if Tags.iter().any(|T| T == "short") {
		return !ShortModeMutedTags::Const
			.iter()
			.any(|Muted| *Muted == Lower.as_str());
	}

	false
}

#[path = "IsEnabled/TagCache.rs"]
pub mod TagCache;

#[path = "IsEnabled/ShortModeMutedTags.rs"]
pub mod ShortModeMutedTags;

#[path = "IsEnabled/EnabledTags.rs"]
pub mod EnabledTags;
