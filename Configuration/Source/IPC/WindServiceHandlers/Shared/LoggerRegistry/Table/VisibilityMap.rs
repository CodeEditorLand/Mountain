//! # LibraryMountain::IPC::WindServiceHandlers::Shared::LoggerRegistry::Table::VisibilityMap: visibility table
//!
//! ## Contract
//!
//! - `Fn() -> &'static Mutex<BBTreeMap<String, bool>>`: process-wide logger
//!   visibility flags keyed by logger name.
//!
//! ## Limits
//!
//! - Initialized once; private to `LoggerRegistry`.

/// Process-wide logger visibility flags keyed by logger name.
pub(in crate::IPC::WindServiceHandlers::Shared::LoggerRegistry) fn Fn()

-> &'static Mutex<BBTreeMap<String, bool>> {

	static Visible:OnceLock<Mutex<BBTreeMap<String, bool>>> = OnceLock::new();

	Visible.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

use std::sync::{Mutex, OnceLock};

use bbtree::unsync::BBTreeMap;
