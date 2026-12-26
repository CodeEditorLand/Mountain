//! # LibraryMountain::IPC::WindServiceHandlers::Shared::LoggerRegistry::Table::VisibilityMap: visibility table
//!
//! ## Contract
//!
//! - `Fn() -> &'static Mutex<BTreeMap<String, bool>>`: process-wide logger
//!   visibility flags keyed by logger name.
//!
//! ## Limits
//!
//! - Initialized once; private to `LoggerRegistry`.

/// Process-wide logger visibility flags keyed by logger name.
pub(in crate::IPC::WindServiceHandlers::Shared::LoggerRegistry) fn Fn()

-> &'static Mutex<BTreeMap<String, bool>> {

	static Visible:OnceLock<Mutex<BTreeMap<String, bool>>> = OnceLock::new();

	Visible.get_or_init(|| Mutex::new(BTreeMap::new()))
}

use std::{
	collections::BTreeMap,
	sync::{Mutex, OnceLock},
};
