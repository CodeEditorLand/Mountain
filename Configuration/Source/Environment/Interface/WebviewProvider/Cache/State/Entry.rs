//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::State::Entry: one cached webview payload and its insertion time

/// One cached webview payload and its insertion time.
pub(crate) struct StateEntryRowType {
	/// Last HTML set for the pair.
	pub(crate) HTML: String,

	/// Wall-clock epoch milliseconds when the entry was inserted or replaced.
	pub(crate) StoredAt: u64,
}

use std::sync::{Mutex, OnceLock};

use super::{
	super::Operations::{
		Clear::Fn as Clear,
		Get::Fn as Get,
		KeyOf::Fn as KeyOf,
		Put::Fn as Put,
	},
	Cache::Fn as Cache,
	CacheCapacity::Const as CacheCapacity,
};
use self::StateEntryRowType as Entry;
