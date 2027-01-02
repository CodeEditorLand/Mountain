//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::HostProbe::Thermal_State::Fn: Thermal_State
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: answers `"nominal"`, `"fair"`,
//!   `"serious"` or `"critical"`.
//! - macOS: `pmset -g therm` `CPU_Speed_Limit` (`100` -> `"nominal"`, `90..=99`
//!   -> `"fair"`, anything else -> `"serious"`).
//! - Windows: `GetSystemPowerStatus` battery-saver flag (`SystemStatusFlag` bit
//!   0): battery saver on -> `"fair"`, otherwise `"nominal"`.
//! - Linux: the hottest `/sys/class/thermal/thermal_zone*/temp` value in
//!   millidegrees Celsius, mapped `< 70 °C` -> `"nominal"`, `70..85 °C` ->
//!   `"fair"`, `85..95 °C` -> `"serious"`, `>= 95 °C` -> `"critical"`; no
//!   readable zone -> `"nominal"`.
//!
//! ## Limits
//!
//! - Windows exposes no public per-zone thermal API to desktop applications;
//!   battery saver is the documented power-throttling signal used here, so a
//!   thermally throttled machine without battery saver still reports
//!   `"nominal"`.
//! - A failed platform probe answers `"nominal"`; `Ok` is always returned.

/// Maps a macOS `CPU_Speed_Limit` percentage to a thermal state.
pub(super) fn From_CPU_Speed_Limit(Limit: u32) -> &'static str {
	match Limit {
		100 => "nominal",

		90..=99 => "fair",

		_ => "serious",
	}
}

/// Maps the Windows battery-saver flag to a thermal state.
pub(super) fn From_Battery_Saver(Saver: bool) -> &'static str {
	if Saver { "fair" } else { "nominal" }
}

/// Maps a Linux thermal-zone temperature in millidegrees Celsius to a state.
pub(super) fn From_Temperature_Millidegrees(Temperature: i64) -> &'static str {
	if Temperature >= 95_000 {
		"critical"
	} else if Temperature >= 85_000 {
		"serious"
	} else if Temperature >= 70_000 {
		"fair"
	} else {
		"nominal"
	}
}

/// `nativeHost:getCurrentThermalState`.
pub fn Fn() -> Result<Value, String> {
	#[cfg(target_os = "macos")]
	{
		match Hosted::Process::Run::Block(
			&Hosted::Process::Specification::Specification::New("pmset")
				.With_Arguments(["-g", "therm"]),
			&Hosted::Process::Cancellation::New(),
		) {
			Ok(Output) => {
				Ok(json!(From_CPU_Speed_Limit(
					Output
						.Stdout
						.Text()
						.lines()
						.find_map(|Line| {
							Line.trim()
								.strip_prefix("CPU_Speed_Limit")
								.and_then(|Rest| Rest.split('=').nth(1))
								.and_then(|Number| {
									Number.trim().parse::<u32>().ok()
								})
						})
						.unwrap_or(100)
				)))
			},

			Err(_) => Ok(json!("nominal")),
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
			return Ok(json!("nominal"));
		}

		// SystemStatusFlag bit 0 is set while battery saver is active.
		let Battery_Saver = Status.system_status_flag & 0x01 != 0;

		Ok(json!(From_Battery_Saver(Battery_Saver)))
	}

	#[cfg(target_os = "linux")]
	{
		Ok(json!(match std::fs::read_dir("/sys/class/thermal")
			.ok()
			.map(|Entries| {
				Entries
					.filter_map(|Entry| Entry.ok())
					.filter(|Entry| {
						Entry
							.file_name()
							.to_string_lossy()
							.starts_with("thermal_zone")
					})
					.filter_map(|Entry| {
						std::fs::read_to_string(Entry.path().join("temp")).ok()
					})
					.filter_map(|Text| Text.trim().parse::<i64>().ok())
					.max()
			})
			.flatten()
		{
			Some(Temperature) => From_Temperature_Millidegrees(Temperature),

			None => "nominal",
		}))
	}

	#[cfg(not(any(
		target_os = "macos",
		target_os = "windows",
		target_os = "linux"
	)))]
	{
		Ok(json!("nominal"))
	}
}

#[cfg(test)]
mod Test {
	use super::{
		From_Battery_Saver,
		From_CPU_Speed_Limit,
		From_Temperature_Millidegrees,
	};

	#[test]
	fn Mac_CPU_Speed_Limit_Mapping() {
		assert_eq!(From_CPU_Speed_Limit(100), "nominal");

		assert_eq!(From_CPU_Speed_Limit(99), "fair");

		assert_eq!(From_CPU_Speed_Limit(90), "fair");

		assert_eq!(From_CPU_Speed_Limit(89), "serious");
	}

	#[test]
	fn Battery_Saver_Maps_To_Fair() {
		assert_eq!(From_Battery_Saver(false), "nominal");

		assert_eq!(From_Battery_Saver(true), "fair");
	}

	#[test]
	fn Linux_Temperature_Bands() {
		assert_eq!(From_Temperature_Millidegrees(45_000), "nominal");

		assert_eq!(From_Temperature_Millidegrees(70_000), "fair");

		assert_eq!(From_Temperature_Millidegrees(85_000), "serious");

		assert_eq!(From_Temperature_Millidegrees(95_000), "critical");
	}
}

use serde_json::{Value, json};
