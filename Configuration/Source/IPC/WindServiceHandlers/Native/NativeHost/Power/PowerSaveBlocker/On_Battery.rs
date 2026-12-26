//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::On_Battery::Fn: On_Battery

/// `nativeHost:isOnBatteryPower`: on macOS the answer is `pmset -g batt`
/// naming `Battery Power`; elsewhere `false`.
pub fn Fn() -> Result<Value, String> {

	#[cfg(target_os = "macos")]
	{
		let Output = crate::ProcessManagement::HiddenCommand::Std("pmset")
			.args(["-g", "batt"])
			.output();

		match Output {
			Ok(Output) => {
				Ok(json!(
					String::from_utf8_lossy(&Output.stdout)
						.contains("Battery Power")
				))
			},

			Err(_) => Ok(json!(false)),
		}
	}

	#[cfg(not(target_os = "macos"))]
	{
		Ok(json!(false))
	}
}

use std::sync::{Mutex, OnceLock};

use serde_json::{Value, json};
