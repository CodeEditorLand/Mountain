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

/// Parsed lowercase `Trace` tag list, initialised on first use.
static TagCache:OnceLock<Vec<String>> = OnceLock::new();

/// The short-mode mute list lives in `Console::DevLog` so every embedder
/// hides the same firehose tags.
const ShortModeMutedTags:&[&str] = Console::DevLog::ShortModeMutedTags;

/// Borrow the cached, lowercased `Trace` tag list.
pub(super) fn EnabledTags() -> &'static Vec<String> {

	TagCache.get_or_init(|| {
		match std::env::var(Diagnostics::Variable_Trace) {
			Ok(Val) => {
				Val.split(',').map(|S| S.trim().to_lowercase()).collect()
			},
			Err(_) => vec![],
		}
	})
}

/// Whether `Tag` is selected by the cached `Trace` rules.
pub fn Fn(Tag:&str) -> bool {

	let Tags = EnabledTags();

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
		return !ShortModeMutedTags
			.iter()
			.any(|Muted| *Muted == Lower.as_str());
	}

	false
}
