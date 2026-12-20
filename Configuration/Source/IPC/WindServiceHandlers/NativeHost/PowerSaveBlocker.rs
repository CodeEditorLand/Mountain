//! # Mountain::IPC::WindServiceHandlers::NativeHost::PowerSaveBlocker: power-save blocker atoms
//!
//! ## Contract
//!
//! - `Start() -> Result<Value, String>`: on macOS spawns `caffeinate -dimsu`,
//!   stores the child under a fresh blocker id in `Blockers` and returns the
//!   id; elsewhere returns `null`.
//! - `Stop(Arguments) -> Result<Value, String>`: kills and reaps the blocker
//!   named by argument 0, returning `true` when found and `false` otherwise.
//! - `Is_Started() -> Result<Value, String>`: prunes exited children and
//!   returns whether any blocker is still running.
//! - `On_Battery() -> Result<Value, String>`: on macOS returns whether `pmset
//!   -g batt` output contains `Battery Power`; elsewhere `false`.
//! - `MUST` answer `Ok` always; a poisoned `Blockers` mutex is recovered
//!   (mechanism: `Err(Poisoned) => Poisoned.into_inner()`).
//! - Refuses `Start` when `caffeinate` cannot spawn; `Err` carries the error
//!   text (mechanism: `Result` and `map_err`).
//!
//! ## Limits
//!
//! - `Start` answers `null` and never creates a blocker off macOS.
//! - `On_Battery` treats a failed `pmset` command as not on battery.
//! - Does not kill children when the process exits.
//!
//! Cohesive mechanism: `Start`, `Stop` and `Is_Started` share the `Blockers`
//! child table and `NextBlocker` counter; splitting them would break their
//! common id space.

use std::sync::{Mutex, OnceLock};

use serde_json::{Value, json};

/// Running blockers: `(blocker id, child process)`.
static Blockers:OnceLock<Mutex<Vec<(u64, std::process::Child)>>> =
	OnceLock::new();

/// Monotonic blocker id.
static NextBlocker:std::sync::atomic::AtomicU64 =
	std::sync::atomic::AtomicU64::new(1);

/// Returns the shared blocker table, initialising it on first use.
fn Table() -> &'static Mutex<Vec<(u64, std::process::Child)>> {

	Blockers.get_or_init(|| Mutex::new(Vec::new()))
}

/// Drop children that have already exited.
fn Prune(Guard:&mut Vec<(u64, std::process::Child)>) {

	Guard.retain_mut(|(_, Child)| !matches!(Child.try_wait(), Ok(Some(_))));
}

/// `nativeHost:startPowerSaveBlocker`: spawns `caffeinate` and answers its
/// blocker id (or `null` where the platform has no `caffeinate`).
///
/// # Errors
///
/// Returns `Err` when `caffeinate` cannot be spawned on macOS.
pub fn Start() -> Result<Value, String> {

	#[cfg(target_os = "macos")]
	{
		let Child = std::process::Command::new("caffeinate")
			.args(["-dimsu"])
			.spawn()
			.map_err(|Error| {
				format!(
					"startPowerSaveBlocker: caffeinate failed to start: \
					 {Error}"
				)
			})?;

		let ID = NextBlocker.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

		let mut Guard = match Table().lock() {
			Ok(Guard) => Guard,

			Err(Poisoned) => Poisoned.into_inner(),
		};

		Prune(&mut Guard);

		Guard.push((ID, Child));

		Ok(json!(ID))
	}

	#[cfg(not(target_os = "macos"))]
	{
		Store::Discard::Ack(Store::Discard::Reason::New(
			"NativeHost:PowerSaveBlocker",
		))
	}
}

/// `nativeHost:stopPowerSaveBlocker`: kills the blocker child named by
/// argument 0 and answers whether one was running.
pub fn Stop(Arguments:&[Value]) -> Result<Value, String> {

	let ID = Arguments.first().and_then(|Each| Each.as_u64()).unwrap_or(0);

	let mut Guard = match Table().lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	match Guard.iter().position(|(Known, _)| *Known == ID) {
		Some(Index) => {
			let (_, mut Child) = Guard.remove(Index);

			let _ = Child.kill();

			let _ = Child.wait();

			Ok(json!(true))
		},

		None => Ok(json!(false)),
	}
}

/// `nativeHost:isPowerSaveBlockerStarted`: whether any blocker child is still
/// running.
pub fn Is_Started() -> Result<Value, String> {

	let mut Guard = match Table().lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	Prune(&mut Guard);

	Ok(json!(!Guard.is_empty()))
}

/// `nativeHost:isOnBatteryPower`: on macOS the answer is `pmset -g batt`
/// naming `Battery Power`; elsewhere `false`.
pub fn On_Battery() -> Result<Value, String> {

	#[cfg(target_os = "macos")]
	{
		let Output =
			std::process::Command::new("pmset").args(["-g", "batt"]).output();

		match Output {
			Ok(Output) => {
				Ok(json!(
					String::from_utf8_lossy(&Output.stdout)
						.contains("Battery Power")
				))
			},

			Err(_) => Ok(json!(false)),
		}
	}

	#[cfg(not(target_os = "macos"))]
	{
		Ok(json!(false))
	}
}
