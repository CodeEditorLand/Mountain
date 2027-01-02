//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::On_Battery::Fn: On_Battery
//!
//! ## Contract
//!
//! - `nativeHost:isOnBatteryPower`: on macOS the answer is `pmset -g batt`
//!   naming `Battery Power`; on Windows it is `GetSystemPowerStatus` reporting
//!   AC line offline on a machine that has a battery; on Linux it is the
//!   `/sys/class/power_supply` probe (`Linux_Power::On_Battery`); elsewhere
//!   `false`.

/// `nativeHost:isOnBatteryPower`.
pub fn Fn() -> Result<Value, String> {
	#[cfg(target_os = "macos")]
	{
		match Hosted::Process::Run::Block(
			&Hosted::Process::Specification::Specification::New("pmset")
				.With_Arguments(["-g", "batt"]),
			&Hosted::Process::Cancellation::New(),
		) {
			Ok(Output) => {
				Ok(json!(Output.Stdout.Text().contains("Battery Power")))
			},

			Err(_) => Ok(json!(false)),
		}
	}

	#[cfg(target_os = "windows")]
	{
		#[repr(C)]
		struct SystemPowerStatus {
			ac_line_status: u8,

			battery_flag: u8,

			battery_life_percent: u8,

			system_status_flag: u8,

			battery_life_time: u32,

			battery_full_life_time: u32,
		}

		#[link(name = "kernel32")]
		unsafe extern "system" {
			fn GetSystemPowerStatus(
				lpSystemPowerStatus: *mut SystemPowerStatus,
			) -> i32;
		}

		let mut Status = SystemPowerStatus {
			ac_line_status: 255,

			battery_flag: 255,

			battery_life_percent: 255,

			system_status_flag: 0,

			battery_life_time: u32::MAX,

			battery_full_life_time: u32::MAX,
		};

		let Succeeded = unsafe { GetSystemPowerStatus(&mut Status) };

		if Succeeded == 0 {
			return Ok(json!(false));
		}

		// AC line status: 0 = offline, 1 = online, 255 = unknown.
		// Battery flag: 128 = no system battery, 255 = unknown.
		Ok(json!(
			Status.ac_line_status == 0
				&& Status.battery_flag != 128
				&& Status.battery_flag != 255
		))
	}

	#[cfg(target_os = "linux")]
	{
		Ok(json!(super::Linux_Power::On_Battery()))
	}

	#[cfg(not(any(
		target_os = "macos",
		target_os = "windows",
		target_os = "linux"
	)))]
	{
		Ok(json!(false))
	}
}

use serde_json::{Value, json};
