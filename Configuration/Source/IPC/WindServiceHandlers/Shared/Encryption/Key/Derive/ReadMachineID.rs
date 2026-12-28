//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Encryption::Key::Derive::ReadMachineID: read platform machine id

/// Reads the platform machine identifier, returning `None` when unavailable.
pub(in crate::IPC::WindServiceHandlers::Shared::Encryption::Key) fn Fn()

-> Option<String> {

	#[cfg(target_os = "macos")]
	{
		match crate::ProcessManagement::HiddenCommand::Std("ioreg")
			.args(["-rd1", "-c", "IOPlatformExpertDevice"])
			.output()

		{
			Ok(Out) => {
				let S = String::from_utf8_lossy(&Out.stdout);

				for Line in S.lines() {
					if Line.contains("IOPlatformUUID") {
						match Line.rfind('"') {
							Some(Start) => {
								let Rest = &Line[..Start];

								match Rest.rfind('"') {
									Some(End) => {
										return Some(
											Rest[End + 1..].to_string(),
										);
									},

									None => {},
								}
							},

							None => {},
						}
					}
				}
			},

			Err(_) => {},
		}
	}

	#[cfg(target_os = "linux")]
	{
		match std::fs::read_to_string("/etc/machine-id") {
			Ok(ID) => {
				let Trimmed = ID.trim().to_string();

				if !Trimmed.is_empty() {
					return Some(Trimmed);
				}
			},

			Err(_) => {},
		}

		match std::fs::read_to_string("/var/lib/dbus/machine-id") {
			Ok(ID) => {
				let Trimmed = ID.trim().to_string();

				if !Trimmed.is_empty() {
					return Some(Trimmed);
				}
			},

			Err(_) => {},
		}
	}

	#[cfg(target_os = "windows")]
	{
		use std::process::Command;

		match crate::ProcessManagement::HiddenCommand::Std("reg")
			.args([
				"query",

				"HKLM\\SOFTWARE\\Microsoft\\Cryptography",

				"/v",

				"MachineGuid",
			])
			.output()

		{
			Ok(Out) => {
				match String::from_utf8_lossy(&Out.stdout)
					.lines()
					.find(|L| L.contains("MachineGuid"))

				{
					Some(Line) => {
						match Line.split_whitespace().last() {
							Some(ID) => {
								return Some(ID.to_string());
							},

							None => {},
						}
					},

					None => {},
				}
			},

			Err(_) => {},
		}
	}

	None
}
