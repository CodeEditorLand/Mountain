//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::Start::Fn: Start

/// `nativeHost:startPowerSaveBlocker`: spawns `caffeinate` and answers its
/// blocker id (or `null` where the platform has no `caffeinate`).
///
/// # Errors
///
/// Returns `Err` when `caffeinate` cannot be spawned on macOS.
pub fn Fn() -> Result<Value, String> {

	#[cfg(target_os = "macos")]
	{
		let Child = crate::ProcessManagement::HiddenCommand::Std("caffeinate")
			.args(["-dimsu"])
			.spawn()
			.map_err(|Error| {
				format!(
					"startPowerSaveBlocker: caffeinate failed to start: \
					 {Error}"
				)
			})?;

		let ID = super::NextBlocker::Const
			.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

		let mut Guard = match super::Table::Fn().lock() {
			Ok(Guard) => Guard,

			Err(Poisoned) => Poisoned.into_inner(),
		};

		super::Prune::Fn(&mut Guard);

		Guard.push((ID, Child));

		Ok(json!(ID))
	}

	#[cfg(not(target_os = "macos"))]
	{
		Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::Struct::New(
				"NativeHost:PowerSaveBlocker",
			),
		)
	}
}

use std::sync::{Mutex, OnceLock};

use serde_json::{Value, json};
