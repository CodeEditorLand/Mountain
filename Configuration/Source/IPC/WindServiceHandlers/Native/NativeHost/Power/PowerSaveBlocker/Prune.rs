//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::Prune::Fn: Prune

/// Drop blockers that have already exited or finished.
pub(super) fn Fn(Guard:&mut Vec<(u64, super::Blocker)>) {

	Guard.retain_mut(|(_, Each)| {
		match Each {
			#[cfg(any(target_os = "macos", target_os = "linux"))]
			super::Blocker::Child(Child) => !matches!(Child.Try_Wait(), Ok(Some(_))),

			#[cfg(target_os = "windows")]
			super::Blocker::Thread { Thread, .. } => !Thread.is_finished(),

			#[cfg(not(any(
				target_os = "macos",
				target_os = "linux",
				target_os = "windows"
			)))]
			super::Blocker::Unsupported => false,
		}
	});
}

use std::sync::{Mutex, OnceLock};

use serde_json::{Value, json};
