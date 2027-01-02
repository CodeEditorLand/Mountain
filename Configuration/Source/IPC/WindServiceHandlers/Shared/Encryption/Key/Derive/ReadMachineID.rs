//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Encryption::Key::Derive::ReadMachineID: read platform machine id

/// Reads the platform machine identifier, returning `None` when unavailable.
pub(in crate::IPC::WindServiceHandlers::Shared::Encryption::Key) fn Fn()
-> Option<String> {
	#[cfg(target_os = "macos")]
	{
		match Hosted::Process::Run::Block(
			&Hosted::Process::Specification::Specification::New("ioreg").With_Arguments([
				"-rd1",
				"-c",
				"IOPlatformExpertDevice",
			]),
			&Hosted::Process::Cancellation::New(),
		) {
			Ok(Out) => {
				let S = Out.Stdout.Text();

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
		match Hosted::Process::Run::Block(
			&Hosted::Process::Specification::Specification::New("reg").With_Arguments([
				"query",
				"HKLM\\SOFTWARE\\Microsoft\\Cryptography",
				"/v",
				"MachineGuid",
			]),
			&Hosted::Process::Cancellation::New(),
		) {
			Ok(Out) => {
				match Out
					.Stdout
					.Text()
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
