//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::State::Cache: leaf

use std::{
	collections::HashMap,
	sync::{Mutex, OnceLock},
	time::Instant,
};

use super::CacheCapacity::Const as CacheCapacity;
use super::Entry::Struct as Entry;
use self::Fn as Cache;
use super::super::Operations::KeyOf::Fn as KeyOf;
use super::super::Operations::Get::Fn as Get;
use super::super::Operations::Put::Fn as Put;
use super::super::Operations::Clear::Fn as Clear;
/// Returns the process-wide cache map.
pub(in crate::Environment::Interface::WebviewProvider::Support::Cache) fn Fn() -> &'static Mutex<HashMap<String, Entry>> {
	static Store:OnceLock<Mutex<HashMap<String, Entry>>> = OnceLock::new();

	Store.get_or_init(|| Mutex::new(HashMap::new()))
}
