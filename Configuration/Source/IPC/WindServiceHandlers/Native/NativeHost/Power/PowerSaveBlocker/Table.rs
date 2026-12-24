//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::Table::Fn: Table
//!

/// Returns the shared blocker table, initialising it on first use.
pub(super) fn Fn() -> &'static Mutex<Vec<(u64, std::process::Child)>> {
	super::Blockers::Const.get_or_init(|| Mutex::new(Vec::new()))
}

use std::sync::{Mutex, OnceLock};

use serde_json::{Value, json};
