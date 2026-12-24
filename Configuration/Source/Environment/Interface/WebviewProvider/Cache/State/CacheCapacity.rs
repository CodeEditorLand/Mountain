//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::State::CacheCapacity: leaf

use std::{
	collections::HashMap,
	sync::{Mutex, OnceLock},
	time::Instant,
};

use self::Const as CacheCapacity;
use super::Entry::Struct as Entry;
use super::Cache::Fn as Cache;
use super::super::Operations::KeyOf::Fn as KeyOf;
use super::super::Operations::Get::Fn as Get;
use super::super::Operations::Put::Fn as Put;
use super::super::Operations::Clear::Fn as Clear;
/// Maximum number of cached `(extension, view type)` payloads.
pub(in crate::Environment::Interface::WebviewProvider::Support::Cache) const Const:usize = 64;
