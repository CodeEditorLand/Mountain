//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::Is_Started::Fn: Is_Started
//!

/// `nativeHost:isPowerSaveBlockerStarted`: whether any blocker child is still
/// running.
pub fn Fn() -> Result<Value, String> {
	let mut Guard = match super::Table::Fn().lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	super::Prune::Fn(&mut Guard);

	Ok(json!(!Guard.is_empty()))
}

use std::sync::{Mutex, OnceLock};

use serde_json::{Value, json};
