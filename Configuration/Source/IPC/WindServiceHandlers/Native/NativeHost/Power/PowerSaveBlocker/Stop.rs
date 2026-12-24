//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::Stop::Fn: Stop
//!

use std::sync::{Mutex, OnceLock};

use serde_json::{Value, json};

/// `nativeHost:stopPowerSaveBlocker`: kills the blocker child named by
/// argument 0 and answers whether one was running.
pub fn Fn(Arguments:&[Value]) -> Result<Value, String> {
	let mut Guard = match super::Table::Fn().lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	match Guard.iter().position(|(Known, _)| {
		*Known == Arguments.first().and_then(|Each| Each.as_u64()).unwrap_or(0)
	}) {
		Some(Index) => {
			let (_, mut Child) = Guard.remove(Index);

			let _ = Child.kill();

			let _ = Child.wait();

			Ok(json!(true))
		},

		None => Ok(json!(false)),
	}
}
