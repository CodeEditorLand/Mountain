//! # Mountain::IPC::WindServiceHandlers::NativeHost::OSProperties
//!
//! ## What this is
//!
//! Wire method `nativeHost:getOSProperties`: returns Electron-shaped
//! `{type, release, arch, platform, cpus}` — `Darwin`/`Windows_NT`/`Linux`,
//! release via `sw_vers`/`cmd /c ver`/`uname -r`, CPU brand+frequency — cached
//! for the process lifetime in `OS_PROPERTIES_CACHE`.
//!
//! ## What it refuses
//!
//! - Command failures: documented fallbacks (`14.0`/`10.0.0`/`6.1.0`); missing
//!   CPU info yields an empty `cpus` array.

use std::sync::OnceLock;

use serde_json::{Value, json};

static OS_PROPERTIES_CACHE:OnceLock<Value> = OnceLock::new();

pub async fn Fn() -> Result<Value, String> {
	match OS_PROPERTIES_CACHE.get() {
		Some(Cached) => {
			return Ok(Cached.clone());
		},

		None => {},
	}

	let Result = compute_os_properties();

	let _ = OS_PROPERTIES_CACHE.set(Result.clone());

	Ok(Result)
}

fn compute_os_properties() -> Value {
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

	let Cpus:Vec<Value> = Sys
		.as_ref()
		.map(|Sys| {
			Sys.cpus()
				.iter()
				.map(|CPU| {
					json!({
						"model": CPU.brand(),
						"speed": CPU.frequency()
					})
				})
				.collect()
		})
		.unwrap_or_default();

	json!({
		"type": OSType,
		"release": Release,
		"arch": std::env::consts::ARCH,
		"platform": std::env::consts::OS,
		"cpus": Cpus
	})
}
