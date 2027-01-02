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
			Hosted::Process::Run::Block(
				&Hosted::Process::Specification::Specification::New("sw_vers")
					.With_Arguments(["-productVersion"]),
				&Hosted::Process::Cancellation::New(),
			)
			.ok()
			.map(|O| O.Stdout.Text().trim().to_string())
			.unwrap_or_else(|| "14.0".to_string())
		}

		#[cfg(target_os = "windows")]
		{
			Hosted::Process::Run::Block(
				&Hosted::Process::Specification::Specification::New("cmd")
					.With_Arguments(["/c", "ver"]),
				&Hosted::Process::Cancellation::New(),
			)
			.ok()
			.map(|O| {
				O.Stdout
					.Text()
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
			Hosted::Process::Run::Block(
				&Hosted::Process::Specification::Specification::New("uname")
					.With_Arguments(["-r"]),
				&Hosted::Process::Cancellation::New(),
			)
			.ok()
			.map(|O| O.Stdout.Text().trim().to_string())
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

	let CPUs: Vec<Value> = M!(Sys.as_ref().map(|Sys| {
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
