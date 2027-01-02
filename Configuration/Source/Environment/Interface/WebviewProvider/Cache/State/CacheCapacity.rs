//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::State::CacheCapacity: maximum number of cached `(extension, view type)` payloads

/// Maximum number of cached `(extension, view type)` payloads.
pub(crate) const Const: usize = 64;

use std::{
	sync::{Mutex, OnceLock},
	time::Instant,
};

use self::Const as CacheCapacity;
use super::{
	super::Operations::{
		Clear::Fn as Clear,
		Get::Fn as Get,
		KeyOf::Fn as KeyOf,
		Put::Fn as Put,
	},
	Cache::Fn as Cache,
	Entry::StateEntryRowType as Entry,
};
