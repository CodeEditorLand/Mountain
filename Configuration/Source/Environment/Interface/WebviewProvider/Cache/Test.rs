//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::Test: tests

/// Put stores, replaces and clears one pair; the key includes both parts,
/// and the bounded cache evicts the oldest insertion at capacity.
#[test]
fn put_get_replace_clear_and_evict() {

	Clear();

	assert_eq!(Get("ext", "view"), None);

	Put("ext", "view", "<p>one</p>");

	assert_eq!(Get("ext", "view"), Some("<p>one</p>".to_string()));

	assert_eq!(Get("ext", "other"), None);

	Put("ext", "view", "<p>two</p>");

	assert_eq!(Get("ext", "view"), Some("<p>two</p>".to_string()));

	Clear();

	assert_eq!(Get("ext", "view"), None);

	for Index in 0..CacheCapacity {
		Put("ext", &format!("view-{Index}"), &format!("html-{Index}"));

		if Index == 0 {
			std::thread::sleep(Duration::from_millis(1));
		}
	}

	Put("ext", "view-new", "html-new");

	assert_eq!(Get("ext", "view-0"), None, "oldest entry is evicted");

	assert_eq!(
		Get("ext", "view-new"),

		Some("html-new".to_string()),

		"new entry is stored"
	);

	Clear();
}

use std::{
	collections::HashMap,
	sync::{Mutex, OnceLock},
	time::{Duration, Instant},
};

use super::{
	Operations::{
		Clear::Fn as Clear,
		Get::Fn as Get,
		KeyOf::Fn as KeyOf,
		Put::Fn as Put,
	},
	State::{
		Cache::Fn as Cache,
		CacheCapacity::Const as CacheCapacity,
		Entry::Struct as Entry,
	},
	*,
};
