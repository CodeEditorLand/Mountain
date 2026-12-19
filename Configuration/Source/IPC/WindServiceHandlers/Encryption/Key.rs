//! # Mountain::IPC::WindServiceHandlers::Encryption::Key: machine-stable encryption key derivation
//!
//! ## Contract
//!
//! - `Fn() -> Result<[u8; 32], String>`: returns the process-wide 256-bit key
//!   derived as `SHA-256("Land-Encryption-v1" + machine_id)` from the macOS
//!   `IOPlatformUUID`, Linux `/etc/machine-id` (then dbus) or Windows
//!   `MachineGuid`.
//! - `MUST` cache the result, including failure, for the process lifetime.
//! - Refuses a missing machine-bound seed with `"encryption unavailable:
//!   machine ID lookup failed"` (mechanism: `Result`, `Option`).
//!
//! ## Limits
//!
//! - Uses a fixed domain prefix; the key is stable for the machine and is not
//!   rotated.
//! - A failed lookup is cached and never retried.
//!
//! Implementation detail: DerivedKey, ComputeKey and ReadMachineID are private
//! and used only by Fn.

use std::sync::OnceLock;

use ring::digest::{SHA256, digest};

/// Process-wide cache of the derived key, including a failed lookup.
static DerivedKey:OnceLock<Option<[u8; 32]>> = OnceLock::new();

/// Returns the process-wide 256-bit encryption key.
///
/// # Errors
///
/// Returns `Err` when no machine-bound seed is available on this system so
/// callers can propagate the failure instead of encrypting with a predictable
/// constant.
pub fn Fn() -> Result<[u8; 32], String> {
	DerivedKey.get_or_init(ComputeKey).ok_or_else(|| {
		"encryption unavailable: machine ID lookup failed".to_string()
	})
}

/// Computes `SHA-256("Land-Encryption-v1" + machine_id)`, or `None` when no
/// machine id is available.
fn ComputeKey() -> Option<[u8; 32]> {
	let MachineID = ReadMachineID()?;

	let Input = format!("Land-Encryption-v1{}", MachineID);

	let Hash = digest(&SHA256, Input.as_bytes());

	let mut Key = [0u8; 32];

	Key.copy_from_slice(Hash.as_ref());

	Some(Key)
}

/// Reads the platform machine identifier, returning `None` when unavailable.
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
