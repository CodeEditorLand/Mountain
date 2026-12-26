//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::HostProbe::Thermal_State::Fn: Thermal_State

/// `nativeHost:getCurrentThermalState`: `nominal`, `fair` or `serious` from
/// `pmset -g therm` on macOS; `nominal` elsewhere.
pub fn Fn() -> Result<Value, String> {

	#[cfg(target_os = "macos")]
	{
		let Output = crate::ProcessManagement::HiddenCommand::Std("pmset")
			.args(["-g", "therm"])
			.output();

		match Output {
			Ok(Output) => {
				Ok(json!(
					(match String::from_utf8_lossy(&Output.stdout)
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
					{
						100 => "nominal",

						90..=99 => "fair",

						_ => "serious",
					})
				))
			},

			Err(_) => Ok(json!("nominal")),
		}
	}

	#[cfg(not(target_os = "macos"))]
	{
		Ok(json!("nominal"))
	}
}

use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};
