//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::OSProperties::ComputeOSProperties: compute host properties

/// Computes the Electron-shaped OS properties from platform commands and
/// sysinfo.
pub(super) fn Fn() -> Value {

	let OSType = match std::env::consts::OS {
		"macos" => "Darwin",

		"windows" => "Windows_NT",

		"linux" => "Linux",

		_ => std::env::consts::OS,
	};

	let Release = {
		#[cfg(target_os = "macos")]
		{
			crate::ProcessManagement::HiddenCommand::Std("sw_vers")
				.arg("-productVersion")
				.output()
				.ok()
				.map(|O| String::from_utf8_lossy(&O.stdout).trim().to_string())
				.unwrap_or_else(|| "14.0".to_string())
		}

		#[cfg(target_os = "windows")]
		{
			crate::ProcessManagement::HiddenCommand::Std("cmd")
				.args(["/c", "ver"])
				.output()
				.ok()
				.map(|O| {
					String::from_utf8_lossy(&O.stdout)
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
			crate::ProcessManagement::HiddenCommand::Std("uname")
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

	let CPUs:Vec<Value> = M!(Sys.as_ref().map(|Sys| {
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

	use sysinfo::System;

	json!({
		"arch": std::env::consts::ARCH,
		"cpus": CPUs,
		"platform": std::env::consts::OS,
		"release": Release,
		"type": OSType
	})
}

use serde_json::{Value, json};
