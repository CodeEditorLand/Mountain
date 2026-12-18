//! # Mountain::IPC::WindServiceHandlers::NativeHost::PowerSaveBlocker
//!
//! ## What this is
//!
//! The power-save blocker atoms behind `nativeHost:{startPowerSaveBlocker,
//! stopPowerSaveBlocker, isPowerSaveBlockerStarted, isOnBatteryPower}`: on
//! macOS a running blocker holds one `caffeinate -dimsu` child keyed by its
//! blocker id, and the battery probe reads `pmset -g batt`.
//!
//! ## Why it exists
//!
//! The four atoms were constants (`false`, `false`, `false`, an id) so a long
//! task never actually kept the machine awake and the battery check always
//! answered "on mains". One module owns the child table so start/stop/query
//! agree.
//!
//! ## What it refuses
//!
//! - A platform without `caffeinate`: `start` answers `null`, `isStarted`
//!   `false`, and `stop` `false` - never a fake id.
//! - A blocker id that is not running: `stop` answers `false`.

use std::{
	sync::{Mutex, OnceLock},
};

use serde_json::{Value, json};

/// Running blockers: `(blocker id, child process)`.
static Blockers:OnceLock<Mutex<Vec<(u64, std::process::Child)>>> =
	OnceLock::new();

/// Monotonic blocker id.
static NextBlocker:std::sync::atomic::AtomicU64 =
	std::sync::atomic::AtomicU64::new(1);

fn Table() -> &'static Mutex<Vec<(u64, std::process::Child)>> {
	Blockers.get_or_init(|| Mutex::new(Vec::new()))
}

/// Drop children that have already exited.
fn Prune(Guard:&mut Vec<(u64, std::process::Child)>) {
	Guard.retain_mut(|(_, Child)| {
		!matches!(Child.try_wait(), Ok(Some(_)))
	});
}

/// `nativeHost:startPowerSaveBlocker`: spawns `caffeinate` and answers its
/// blocker id (or `null` where the platform has no `caffeinate`).
pub fn Start() -> Result<Value, String> {
	#[cfg(target_os = "macos")]
	{
		let Child = std::process::Command::new("caffeinate")
			.args(["-dimsu"])
			.spawn()
			.map_err(|Error| {
				format!("startPowerSaveBlocker: caffeinate failed to start: {Error}")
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
		Ok(Value::Null)
	}
}

/// `nativeHost:stopPowerSaveBlocker`: kills the blocker child named by
/// argument 0 and answers whether one was running.
pub fn Stop(Arguments:&[Value]) -> Result<Value, String> {
	let ID = Arguments
		.first()
		.and_then(|Each| Each.as_u64())
		.unwrap_or(0);

	let mut Guard = match Table().lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	let Found = Guard.iter().position(|(Known, _)| *Known == ID);

	match Found {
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
		let Output = std::process::Command::new("pmset")
			.args(["-g", "batt"])
			.output();

		match Output {
			Ok(Output) => {
				let Text = String::from_utf8_lossy(&Output.stdout);

				Ok(json!(Text.contains("Battery Power")))
			},

			Err(_) => Ok(json!(false)),
		}
	}

	#[cfg(not(target_os = "macos"))]
	{
		Ok(json!(false))
	}
}
