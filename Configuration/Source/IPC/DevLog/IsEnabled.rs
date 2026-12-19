//! # Mountain::IPC::DevLog::IsEnabled
//!
//! ## What this is
//!
//! Tag-resolution helper: reads `Trace` once into a static list and matches
//! four rules per call — explicit tag match wins, `all` opens everything,
//! `short` opens everything except the firehose-mute list
//! (`ShortModeMutedTags`), otherwise closed.
//!
//! ## What it refuses
//!
//! - An unset or empty `Trace`: every tag is disabled.

use std::sync::OnceLock;

static TagCache:OnceLock<Vec<String>> = OnceLock::new();

/// The short-mode mute list lives in `Console::DevLog` so every embedder
/// hides the same firehose tags.
const ShortModeMutedTags:&[&str] = Console::DevLog::ShortModeMutedTags;

pub(super) fn EnabledTags() -> &'static Vec<String> {
	TagCache.get_or_init(|| {
		match std::env::var("Trace") {
			Ok(Val) => {
				Val.split(',').map(|S| S.trim().to_lowercase()).collect()
			},
			Err(_) => vec![],
		}
	})
}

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
