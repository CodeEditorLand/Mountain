//! # Mountain::IPC::WindServiceHandlers::NativeHost::HostProbe
//!
//! ## What this is
//!
//! Host probes that used to be constants: `Window_Count` (the number of Tauri
//! webview windows), `Thermal_State` (`pmset -g therm` on macOS, `nominal`
//! elsewhere), `Is_Admin` (`id -u` == 0 on Unix) and the always-on-top flag
//! (`Toggle_Always_On_Top` / `Is_Always_On_Top`) shared between the toggle
//! and the query atoms.
//!
//! ## Why it exists
//!
//! The router answered these atoms with literals (`1`, `"nominal"`, `false`),
//! so the workbench's window list, thermal throttling hint, admin check and
//! always-on-top query never reflected the machine.
//!
//! ## What it refuses
//!
//! - A platform command that fails or is absent: the safe default (`1`,
//!   `"nominal"`, `false`), never a panic.

use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

/// The main window's always-on-top flag, shared by toggle and query.
static AlwaysOnTop:AtomicBool = AtomicBool::new(false);

/// `nativeHost:getWindowCount`: the number of open Tauri windows (at least 1
/// while the app runs).
pub fn Window_Count(ApplicationHandle:&AppHandle) -> Result<Value, String> {
	let Count = ApplicationHandle.webview_windows().len();

	Ok(json!(Count.max(1)))
}

/// `nativeHost:isWindowAlwaysOnTop`: the flag the toggle last set.
pub fn Is_Always_On_Top() -> Result<Value, String> {
	Ok(json!(AlwaysOnTop.load(Ordering::Relaxed)))
}

/// Toggle the main window's always-on-top flag and return the new value.
pub fn Toggle_Always_On_Top(
	ApplicationHandle:&AppHandle,
) -> Result<Value, String> {
	let Next = !AlwaysOnTop.fetch_xor(true, Ordering::Relaxed);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let _ = Window.set_always_on_top(Next);
		},

		None => {},
	}

	Ok(json!(Next))
}

/// `nativeHost:getCurrentThermalState`: `nominal`, `fair` or `serious` from
/// `pmset -g therm` on macOS; `nominal` elsewhere.
pub fn Thermal_State() -> Result<Value, String> {
	#[cfg(target_os = "macos")]
	{
		let Output =
			std::process::Command::new("pmset").args(["-g", "therm"]).output();

		match Output {
			Ok(Output) => {
				let Text = String::from_utf8_lossy(&Output.stdout);

				let Limit = Text
					.lines()
					.find_map(|Line| {
						Line.trim()
							.strip_prefix("CPU_Speed_Limit")
							.and_then(|Rest| Rest.split('=').nth(1))
							.and_then(|Number| {
								Number.trim().parse::<u32>().ok()
							})
					})
					.unwrap_or(100);

				let State = match Limit {
					100 => "nominal",

					90..=99 => "fair",

					_ => "serious",
				};

				Ok(json!(State))
			},

			Err(_) => Ok(json!("nominal")),
		}
	}

	#[cfg(not(target_os = "macos"))]
	{
		Ok(json!("nominal"))
	}
}

/// `nativeHost:isAdmin`: whether the process runs as root (`id -u` == 0).
pub fn Is_Admin() -> Result<Value, String> {
	#[cfg(unix)]
	{
		let Output = std::process::Command::new("id").arg("-u").output();

		match Output {
			Ok(Output) => {
				let Text = String::from_utf8_lossy(&Output.stdout);

				Ok(json!(Text.trim() == "0"))
			},

			Err(_) => Ok(json!(false)),
		}
	}

	#[cfg(not(unix))]
	{
		Ok(json!(false))
	}
}
