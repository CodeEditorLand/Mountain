//! # Mountain::IPC::WindServiceHandlers::NativeHost::OSProperties: returns host properties
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: returns Electron-shaped `{arch, cpus,
//!   platform, release, type}` with `Darwin`/`Windows_NT`/`Linux` for `type`,
//!   the release from `sw_vers -productVersion` / `cmd /c ver` / `uname -r`,
//!   and each CPU's `model` and `speed`; caches the result for the process
//!   lifetime in `OSPropertiesCache`.
//! - `MUST` return the fallback release (`14.0`, `10.0.0`, `6.1.0`, `0.0.0` off
//!   the three hosts) when the command fails or cannot be parsed (mechanism:
//!   `unwrap_or_else` and `unwrap_or`).
//! - `MUST` answer `Ok` always; a failed `System::new()` yields an empty `cpus`
//!   array (mechanism: `M!(... |> Default)`).
//!
//! ## Limits
//!
//! - The cache is never invalidated; later calls return the first computed
//!   value.
//! - Does not guarantee the platform command is present or its output is
//!   well-formed.
//!
//! Implementation detail: `OSPropertiesCache` is read only by `Fn`;
//! `ComputeOSProperties` is its private helper.

use std::sync::OnceLock;

use serde_json::{Value, json};

/// Cached OS properties for the process lifetime.
static OSPropertiesCache:OnceLock<Value> = OnceLock::new();

/// Returns the cached Electron-shaped OS properties, computing them on first
/// use.
///
/// Always returns `Ok`.
pub async fn Fn() -> Result<Value, String> {
	match OSPropertiesCache.get() {
		Some(Cached) => {
			return Ok(Cached.clone());
		},

		None => {},
	}

	let Result = ComputeOSProperties();

	let _ = OSPropertiesCache.set(Result.clone());

	Ok(Result)
}

/// Computes the Electron-shaped OS properties from platform commands and
/// sysinfo.
fn ComputeOSProperties() -> Value {
	use sysinfo::System;

	let OSType = match std::env::consts::OS {
		"macos" => "Darwin",

		"windows" => "Windows_NT",

		"linux" => "Linux",

		_ => std::env::consts::OS,
	};

	let Release = {
		#[cfg(target_os = "macos")]
		{
			std::process::Command::new("sw_vers")
				.arg("-productVersion")
				.output()
				.ok()
				.map(|O| String::from_utf8_lossy(&O.stdout).trim().to_string())
				.unwrap_or_else(|| "14.0".to_string())
		}

		#[cfg(target_os = "windows")]
		{
			std::process::Command::new("cmd")
				.args(["/c", "ver"])
				.output()
				.ok()
				.map(|O| {
					let Output = String::from_utf8_lossy(&O.stdout);

					Output
						.split('[')
						.nth(1)
						.and_then(|S| S.split(']').next())
						.and_then(|S| S.strip_prefix("Version "))
						.unwrap_or("10.0.0")
						.to_string()
				})
				.unwrap_or_else(|| "10.0.0".to_string())
		}

		#[cfg(target_os = "linux")]
		{
			std::process::Command::new("uname")
				.arg("-r")
				.output()
				.ok()
				.map(|O| String::from_utf8_lossy(&O.stdout).trim().to_string())
				.unwrap_or_else(|| "6.1.0".to_string())
		}

		#[cfg(not(any(
			target_os = "macos",
			target_os = "windows",
			target_os = "linux"
		)))]
		{
			"0.0.0".to_string()
		}
	};

	let mut Sys = System::new().ok();

	match Sys.as_mut() {
		Some(Sys) => {
			Sys.refresh_cpu_all();
		},

		None => {},
	}

	let Cpus:Vec<Value> = M!(Sys.as_ref().map(|Sys| {
		Sys.cpus()
			.iter()
			.map(|CPU| {
				json!({
					"model": CPU.brand(),
					"speed": CPU.frequency()
				})
			})
			.collect()
	}) |> Default);

	json!({
		"arch": std::env::consts::ARCH,
		"cpus": Cpus,
		"platform": std::env::consts::OS,
		"release": Release,
		"type": OSType
	})
}
