//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::Operations::Clear: drops every cached payload

/// Drops every cached payload.
#[allow(dead_code)]
pub(crate) fn Fn() {
	if let Ok(mut Guard) = Cache().lock() {
		Guard.clear();
	}
}

use std::{
	sync::{Mutex, OnceLock},
	time::Instant,
};

use super::{
	super::State::{
		Cache::Fn as Cache,
		CacheCapacity::Const as CacheCapacity,
		Entry::StateEntryRowType as Entry,
	},
	Get::Fn as Get,
	KeyOf::Fn as KeyOf,
	Put::Fn as Put,
};
use self::Fn as Clear;
