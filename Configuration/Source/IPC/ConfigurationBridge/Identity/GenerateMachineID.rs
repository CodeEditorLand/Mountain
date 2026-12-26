impl Struct {

	/// Generate a machine ID from the platform serial or UUID, falling back to
	/// hostname plus millisecond timestamp.
	pub(in crate::IPC::ConfigurationBridge) async fn GenerateMachineID(
		&self,
	) -> Result<String, String> {
		// Platform-specific probes, then a hostname/timestamp fallback.
		#[cfg(target_os = "macos")]
		{
			// Get macOS serial number using system_profiler
			let result = M!(crate::ProcessManagement::HiddenCommand::Std("system_profiler")
				.arg("SPHardwareDataType")
				.arg("-json")
				.output()
				|> Context("Failed to execute system_profiler"))?;

			use std::process::Command;

			if result.status.success() {
				match serde_json::from_str::<serde_json::Value>(
					&String::from_utf8_lossy(&result.stdout),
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
			let result = M!(crate::ProcessManagement::HiddenCommand::Std("wmic")
				.arg("csproduct")
				.arg("get")
				.arg("UUID")
				.output()
				|> Context("Failed to execute wmic"))?;

			use std::process::Command;

			if result.status.success() {
				let output_str = String::from_utf8_lossy(&result.stdout);

				let lines:Vec<&str> = output_str.lines().collect();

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

			M!(std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			|> Map(|Each| Each.as_millis())
			|> Default)
		))
	}
}

use super::*;
