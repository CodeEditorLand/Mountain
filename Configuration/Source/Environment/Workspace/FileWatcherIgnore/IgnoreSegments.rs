//! # LibraryMountain::Environment::Workspace::FileWatcherIgnore::IgnoreSegments: active ignore list resolved from the current process environment

/// Active ignore list resolved from the current process environment.
/// `WatchIgnore` overrides the default; an empty string disables filtering
/// entirely.
///
/// The environment is read on every call and the resolved list is cached per
/// observed raw value, so a `WatchIgnore` change made after the first event is
/// observed on the next event without rebuilding the list on every event.
pub(crate) fn Fn() -> Arc<Vec<String>> {
	let Raw = Hosted::Environment::Read::String("WatchIgnore");

	let mut Guard = match Cache().lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	match Guard.as_ref() {
		Some((CachedRaw, Segments)) if *CachedRaw == Raw => {
			Arc::clone(Segments)
		},

		_ => {
			let Segments = Arc::new(SegmentsOf(Raw.as_deref()));

			*Guard = Some((Raw, Arc::clone(&Segments)));

			Segments
		},
	}
}

/// Resolves the active ignore segments from a raw `WatchIgnore` value.
pub(crate) fn SegmentsOf(Raw: Option<&str>) -> Vec<String> {
	match Raw {
		Some(Raw) if Raw.is_empty() => Vec::new(),

		Some(Raw) => {
			Raw.split(':')
				.map(|S| S.trim().to_string())
				.filter(|S| !S.is_empty())
				.collect()
		},

		None => {
			Hosted::Watch::Ignore::Default_Segments
				.iter()
				.map(|S| (*S).to_string())
				.collect()
		},
	}
}

type Cached = Option<(Option<String>, Arc<Vec<String>>)>;

fn Cache() -> &'static Mutex<Cached> {
	static Cache: OnceLock<Mutex<Cached>> = OnceLock::new();

	Cache.get_or_init(|| Mutex::new(None))
}

use std::sync::{Arc, Mutex, OnceLock};
