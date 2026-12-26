//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::State::Cache: leaf

/// Returns the process-wide cache map.
pub(crate) fn Fn() -> &'static Mutex<HashMap<String, Entry>> {

	static Store:OnceLock<Mutex<HashMap<String, Entry>>> = OnceLock::new();

	Store.get_or_init(|| Mutex::new(HashMap::new()))
}

use std::{
	collections::HashMap,
	sync::{Mutex, OnceLock},
	time::Instant,
};

use super::{
	super::Operations::{
		Clear::Fn as Clear,
		Get::Fn as Get,
		KeyOf::Fn as KeyOf,
		Put::Fn as Put,
	},
	CacheCapacity::Const as CacheCapacity,
	Entry::Struct as Entry,
};

use self::Fn as Cache;
