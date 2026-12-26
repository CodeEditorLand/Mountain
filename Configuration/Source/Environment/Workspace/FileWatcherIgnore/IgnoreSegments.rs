//! # LibraryMountain::Environment::Workspace::FileWatcherIgnore::IgnoreSegments: fn

/// Lazily-resolved active ignore list. `WatchIgnore` overrides
/// the default; an empty string disables filtering entirely.
pub(crate) fn Fn() -> &'static Vec<String> {

	static Cache:OnceLock<Vec<String>> = OnceLock::new();

	Cache.get_or_init(|| {
		match std::env::var("WatchIgnore") {
			Ok(Raw) if Raw.is_empty() => Vec::new(),
			Ok(Raw) => {
				Raw.split(':')
					.map(|S| S.trim().to_string())
					.filter(|S| !S.is_empty())
					.collect()
			},
			Err(_) => {
				DefaultIgnoreSegments::Const
					.iter()
					.map(|S| (*S).to_string())
					.collect()
			},
		}
	})
}

use std::sync::OnceLock;

use super::DefaultIgnoreSegments;
