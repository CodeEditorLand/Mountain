//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::Operations::Clear: leaf

use std::{
	collections::HashMap,
	sync::{Mutex, OnceLock},
	time::Instant,
};

use super::super::State::CacheCapacity::Const as CacheCapacity;
use super::super::State::Entry::Struct as Entry;
use super::super::State::Cache::Fn as Cache;
use super::KeyOf::Fn as KeyOf;
use super::Get::Fn as Get;
use super::Put::Fn as Put;
use self::Fn as Clear;
/// Drops every cached payload.
#[allow(dead_code)]
pub(in crate::Environment::Interface::WebviewProvider) fn Fn() {
	if let Ok(mut Guard) = Cache().lock() {
		Guard.clear();
	}
}
