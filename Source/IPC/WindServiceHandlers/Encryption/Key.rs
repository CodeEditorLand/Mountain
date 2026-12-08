//! Machine-stable 256-bit key derivation for AES-256-GCM.
//!
//! The key is derived once per process from the host's hardware UUID using
//! SHA-256: `key = SHA-256("Land-Encryption-v1" ++ machine_id)`.
//!
//! If the machine ID cannot be obtained on this system, `DeriveKey` returns
//! `Err` so callers can surface a meaningful error rather than silently
//! falling back to a constant key that is identical on every affected machine.
//! Implementation detail: `DERIVED_KEY`, `ComputeKey`, `ReadMachineID` are read
//! by `Fn` alone, so they live here rather than at their own address.

use std::sync::OnceLock;

use ring::digest::{SHA256, digest};

static DERIVED_KEY:OnceLock<Option<[u8; 32]>> = OnceLock::new();

/// Returns the process-wide 256-bit encryption key.
///
/// Returns `Err` when no machine-bound seed is available on this system so
/// that callers can propagate the failure instead of encrypting with a
/// predictable constant.
pub fn Fn() -> Result<[u8; 32], String> {
	DERIVED_KEY.get_or_init(ComputeKey).ok_or_else(|| {
		"encryption unavailable: machine ID lookup failed".to_string()
	})
}

fn ComputeKey() -> Option<[u8; 32]> {
	let MachineID = ReadMachineID()?;

	let Input = format!("Land-Encryption-v1{}", MachineID);

	let Hash = digest(&SHA256, Input.as_bytes());

	let mut Key = [0u8; 32];

	Key.copy_from_slice(Hash.as_ref());

	Some(Key)
}

fn ReadMachineID() -> Option<String> {
	#[cfg(target_os = "macos")]
	{
		match std::process::Command::new("ioreg")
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

		match Command::new("reg")
			.args([
				"query",
				"HKLM\\SOFTWARE\\Microsoft\\Cryptography",
				"/v",
				"MachineGuid",
			])
			.output()
		{
			Ok(Out) => {
				let S = String::from_utf8_lossy(&Out.stdout);

				match S.lines().find(|L| L.contains("MachineGuid")) {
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
