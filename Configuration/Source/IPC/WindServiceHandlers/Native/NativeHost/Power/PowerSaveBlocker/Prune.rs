//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::Prune::Fn: Prune
//!

/// Drop children that have already exited.
pub(super) fn Fn(Guard:&mut Vec<(u64, std::process::Child)>) {
	Guard.retain_mut(|(_, Child)| !matches!(Child.try_wait(), Ok(Some(_))));
}

use std::sync::{Mutex, OnceLock};

use serde_json::{Value, json};
