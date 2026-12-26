//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::State::Entry: leaf

/// One cached webview payload and its insertion time.
pub(crate) struct Struct {

	/// Last HTML set for the pair.
	pub(crate) HTML:String,

	/// Instant the entry was inserted or replaced.
	pub(crate) StoredAt:Instant,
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
	Cache::Fn as Cache,
	CacheCapacity::Const as CacheCapacity,
};

use self::Struct as Entry;
