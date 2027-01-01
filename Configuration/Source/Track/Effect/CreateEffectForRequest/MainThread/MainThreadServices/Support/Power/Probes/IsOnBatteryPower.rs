//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power::Probes::IsOnBatteryPower: battery-power probe

/// Whether the host is running on battery power.
#[cfg(target_os = "windows")]
pub(crate) fn Fn() -> bool {
	#[repr(C)]
	struct SystemPowerStatus {
		ACLineStatus: u8,

		BatteryFlag: u8,

		BatteryLifePercent: u8,

		SystemStatusFlag: u8,

		BatteryLifeTime: u32,

		BatteryFullLifeTime: u32,
	}

	#[link(name = "kernel32")]
	unsafe extern "system" {
		fn GetSystemPowerStatus(Status: *mut SystemPowerStatus) -> i32;
	}

	let mut Status = SystemPowerStatus {
		ACLineStatus: 255,

		BatteryFlag: 0,

		BatteryLifePercent: 255,

		SystemStatusFlag: 0,

		BatteryLifeTime: 0xFFFF_FFFF,

		BatteryFullLifeTime: 0xFFFF_FFFF,
	};

	// SAFETY: `Status` is a valid, correctly sized `SYSTEM_POWER_STATUS`.
	let Success = unsafe { GetSystemPowerStatus(&mut Status) };

	Success != 0 && Status.ACLineStatus == 0
}

/// Non-Windows fallback: no battery probe, report mains power.
#[cfg(not(target_os = "windows"))]
pub(crate) fn Fn() -> bool { false }
