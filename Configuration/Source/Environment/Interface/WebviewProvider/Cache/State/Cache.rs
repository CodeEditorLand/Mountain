//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::State::Cache: returns the process-wide cache map

/// Returns the process-wide cache map.
pub(crate) fn Fn() -> &'static Mutex<BBTreeMap<String, Entry>> {
	static Store: OnceLock<Mutex<BBTreeMap<String, Entry>>> = OnceLock::new();

	Store.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

use std::{
	sync::{Mutex, OnceLock},
	time::Instant,
};

use bbtree::unsync::BBTreeMap;

use super::{
	super::Operations::{
		Clear::Fn as Clear,
		Get::Fn as Get,
		KeyOf::Fn as KeyOf,
		Put::Fn as Put,
	},
	CacheCapacity::Const as CacheCapacity,
	Entry::StateEntryRowType as Entry,
};
use self::Fn as Cache;
