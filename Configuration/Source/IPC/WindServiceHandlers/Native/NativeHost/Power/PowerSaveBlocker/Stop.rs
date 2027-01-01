//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::Stop::Fn: Stop

/// `nativeHost:stopPowerSaveBlocker`: stops the blocker named by argument 0
/// and answers whether one was running.
pub fn Fn(Arguments: &[Value]) -> Result<Value, String> {
	let Removed = {
		let mut Guard = match super::Table::Fn().lock() {
			Ok(Guard) => Guard,

			Err(Poisoned) => Poisoned.into_inner(),
		};

		match Guard.iter().position(|(Known, _)| {
			*Known
				== Arguments.first().and_then(|Each| Each.as_u64()).unwrap_or(0)
		}) {
			Some(Index) => Some(Guard.remove(Index).1),

			None => None,
		}
	};

	match Removed {
		Some(Each) => {
			match Each {
				#[cfg(any(target_os = "macos", target_os = "linux"))]
				super::Blocker::Child(mut Child) => {
					Child.Terminate();

					// swallow-policy: justified: teardown waits for the
					// terminated blocker child; the exit status is not needed
					let _ = Child.Wait_Blocking();
				},

				#[cfg(target_os = "windows")]
				super::Blocker::Thread { Stop, Thread } => {
					let _ = Stop.send(());

					let _ = Thread.join();
				},

				#[cfg(not(any(
					target_os = "macos",
					target_os = "linux",
					target_os = "windows"
				)))]
				super::Blocker::Unsupported => {},
			}

			Ok(json!(true))
		},

		None => Ok(json!(false)),
	}
}

use std::sync::{Mutex, OnceLock};

use serde_json::{Value, json};
