//! # LibraryMountain::IPC::ConfigurationBridge::Identity::GenerateMachineID: generate a machine ID from the platform serial or UUID, falling back to hostname plus millisecond timestamp

impl IPCConfigurationBridge {
	/// Generate a machine ID from the platform serial or UUID, falling back to
	/// hostname plus millisecond timestamp.
	pub(in crate::IPC::ConfigurationBridge) async fn GenerateMachineID(
		&self,
	) -> Result<String, String> {
		// Platform-specific probes, then a hostname/timestamp fallback.
		#[cfg(target_os = "macos")]
		{
			// Get macOS serial number using system_profiler
			let result = M!(Hosted::Process::Run::Block(
				&Hosted::Process::Specification::Specification::New("system_profiler")
					.With_Arguments(["SPHardwareDataType", "-json"]),

				&Hosted::Process::Cancellation::New(),
			)
				|> Context("Failed to execute system_profiler"))?;

			if result.Success {
				match serde_json::from_str::<serde_json::Value>(
					&result.Stdout.Text(),
				) {
					Ok(json) => {
						match json["SPHardwareDataType"][0]["serial_number"]
							.as_str()
						{
							Some(serial) => {
								return Ok(format!("mac-{}", serial));
							},

							None => {},
						}
					},

					Err(_) => {},
				}
			}
		}

		#[cfg(target_os = "windows")]
		{
			// Get Windows machine ID using wmic
			let result = M!(Hosted::Process::Run::Block(
				&Hosted::Process::Specification::Specification::New("wmic")
					.With_Arguments(["csproduct", "get", "UUID"]),

				&Hosted::Process::Cancellation::New(),
			)
				|> Context("Failed to execute wmic"))?;

			if result.Success {
				let output_str = result.Stdout.Text();

				let lines: Vec<&str> = output_str.lines().collect();

				if lines.len() > 1 {
					let uuid = lines[1].trim();

					if !uuid.is_empty() {
						return Ok(format!("win-{}", uuid));
					}
				}
			}
		}

		#[cfg(target_os = "linux")]
		{
			// Try to read machine-id from /etc/machine-id
			match fs::read_to_string("/etc/machine-id") {
				Ok(content) => {
					let machine_id = content.trim();

					if !machine_id.is_empty() {
						return Ok(format!("linux-{}", machine_id));
					}
				},

				Err(_) => {},
			}

			use std::fs;

			// Fallback to /var/lib/dbus/machine-id
			match fs::read_to_string("/var/lib/dbus/machine-id") {
				Ok(content) => {
					let machine_id = content.trim();

					if !machine_id.is_empty() {
						return Ok(format!("linux-{}", machine_id));
					}
				},

				Err(_) => {},
			}
		}

		// Fallback: Generate a unique ID based on hostname and timestamp

		Ok(format!(
			"fallback-{}-{}",
			M!(M!(hostname::get() |> Context("Failed to get hostname"))?
				|> Lossy),
			Hosted::Time::Now_Millis::Fn()
		))
	}
}

use super::*;
