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

use super::CacheCapacity::Const as CacheCapacity;
use self::Struct as Entry;
use super::Cache::Fn as Cache;
use super::super::Operations::KeyOf::Fn as KeyOf;
use super::super::Operations::Get::Fn as Get;
use super::super::Operations::Put::Fn as Put;
use super::super::Operations::Clear::Fn as Clear;
