//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::Linux_Power: Linux sysfs power supply probe
//!
//! ## Contract
//!
//! - `On_Battery() -> bool`: reads every `/sys/class/power_supply/*` entry's
//!   `type`, `status` and `online` files and reports whether the machine is
//!   running on battery power: a `Battery` with `status == Discharging`, or a
//!   `Battery` present while a `Mains` adapter reports `online == 0`.
//! - `From_Entries(Entries) -> bool`: pure decision over `(type, status,
//!   online)` rows, unit-tested on every host.
//!
//! ## Limits
//!
//! - Linux only; a missing `/sys/class/power_supply` or unreadable files answer
//!   `false`.
//! - Does not parse `energy_now`/`power_now` or battery percentage.

/// Decides battery power from `(type, status, online)` sysfs rows.
pub(super) fn From_Entries(Entries: &[(String, String, String)]) -> bool {
	let mut Has_Battery = false;

	let mut Discharging = false;

	let mut Mains_Offline = false;

	for (Kind, Status, Online) in Entries {
		if Kind.eq_ignore_ascii_case("Battery") {
			Has_Battery = true;

			if Status.eq_ignore_ascii_case("Discharging") {
				Discharging = true;
			}
		} else if Kind.eq_ignore_ascii_case("Mains") && Online.trim() == "0" {
			Mains_Offline = true;
		}
	}

	Discharging || (Has_Battery && Mains_Offline)
}

/// Reads `/sys/class/power_supply` and reports whether on battery power.
#[cfg(target_os = "linux")]
pub(super) fn On_Battery() -> bool {
	let Ok(Entries) = std::fs::read_dir("/sys/class/power_supply") else {
		return false;
	};

	let Rows: Vec<(String, String, String)> = Entries
		.filter_map(|Entry| Entry.ok())
		.map(|Entry| {
			let Path = Entry.path();

			let Read = |Name: &str| {
				std::fs::read_to_string(Path.join(Name))
					.map(|Text| Text.trim().to_string())
					.unwrap_or_default()
			};

			(Read("type"), Read("status"), Read("online"))
		})
		.collect();

	From_Entries(&Rows)
}

#[cfg(test)]
mod Test {
	use super::From_Entries;

	fn Row(Kind: &str, Status: &str, Online: &str) -> (String, String, String) {
		(Kind.to_string(), Status.to_string(), Online.to_string())
	}

	#[test]
	fn Discharging_Battery_Is_On_Battery() {
		assert!(From_Entries(&[Row("Battery", "Discharging", "")]));
	}

	#[test]
	fn Charging_Battery_With_Online_Mains_Is_Not_On_Battery() {
		assert!(!From_Entries(&[
			Row("Battery", "Charging", ""),
			Row("Mains", "Unknown", "1"),
		]));
	}

	#[test]
	fn Battery_With_Offline_Mains_Is_On_Battery() {
		assert!(From_Entries(&[
			Row("Battery", "Full", ""),
			Row("Mains", "Unknown", "0"),
		]));
	}

	#[test]
	fn Mains_Only_Desktop_Is_Not_On_Battery() {
		assert!(!From_Entries(&[Row("Mains", "Unknown", "1")]));
	}
}
