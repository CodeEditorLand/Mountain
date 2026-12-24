//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::State::Entry: leaf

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
/// One cached webview payload and its insertion time.
pub(in crate::Environment::Interface::WebviewProvider::Support::Cache) struct Struct {
	/// Last HTML set for the pair.
	pub(in crate::Environment::Interface::WebviewProvider::Support::Cache) HTML:String,

	/// Instant the entry was inserted or replaced.
	pub(in crate::Environment::Interface::WebviewProvider::Support::Cache) StoredAt:Instant,
}
