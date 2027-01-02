//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::Start::Fn: Start

/// `nativeHost:startPowerSaveBlocker`: spawns `caffeinate` on macOS,
/// `systemd-inhibit` on Linux or starts a `SetThreadExecutionState` thread on
/// Windows and answers its blocker id (or `null` where the platform has no
/// blocker backend).
///
/// # Errors
///
/// Returns `Err` when `caffeinate`/`systemd-inhibit` cannot be spawned or the
/// execution-state thread cannot be started.
pub fn Fn() -> Result<Value, String> {
	#[cfg(target_os = "macos")]
	{
		let Child = Hosted::Process::Spawn::Live(
			&Hosted::Process::Specification::Specification::New("caffeinate")
				.With_Arguments(["-dimsu"])
				.With_Stdin(Hosted::Process::Stdin::Stdin::Inherit)
				.With_Stdout(Hosted::Process::Output::Output::Inherit)
				.With_Stderr(Hosted::Process::Output::Output::Inherit),
			Hosted::Platform::Process::Ownership::Policy::Enum::Owned,
			None,
		)
		.map_err(|Error| {
			format!(
				"startPowerSaveBlocker: caffeinate failed to start: \
				 {Error}"
			)
		})?;

		let ID = super::NextBlocker::Const
			.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

		let mut Guard = match super::Table::Fn().lock() {
			Ok(Guard) => Guard,

			Err(Poisoned) => Poisoned.into_inner(),
		};

		super::Prune::Fn(&mut Guard);

		Guard.push((ID, super::Blocker::Child(Child)));

		Ok(json!(ID))
	}

	#[cfg(target_os = "linux")]
	{
		let Child = Hosted::Process::Spawn::Live(
			&Hosted::Process::Specification::Specification::New("systemd-inhibit")
				.With_Arguments([
					"--what=idle:sleep",
					"--who=Land",
					"--why=PowerSaveBlocker",
					"--mode=block",
					"sleep",
					"infinity",
				])
				.With_Stdin(Hosted::Process::Stdin::Stdin::Inherit)
				.With_Stdout(Hosted::Process::Output::Output::Inherit)
				.With_Stderr(Hosted::Process::Output::Output::Inherit),
			Hosted::Platform::Process::Ownership::Policy::Enum::Owned,
			None,
		)
		.map_err(|Error| {
			format!(
				"startPowerSaveBlocker: systemd-inhibit failed to start: \
				 {Error}"
			)
		})?;

		let ID = super::NextBlocker::Const
			.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

		let mut Guard = match super::Table::Fn().lock() {
			Ok(Guard) => Guard,

			Err(Poisoned) => Poisoned.into_inner(),
		};

		super::Prune::Fn(&mut Guard);

		Guard.push((ID, super::Blocker::Child(Child)));

		Ok(json!(ID))
	}

	#[cfg(target_os = "windows")]
	{
		#[link(name = "kernel32")]
		unsafe extern "system" {
			fn SetThreadExecutionState(esFlags: u32) -> u32;
		}

		const ES_CONTINUOUS: u32 = 0x8000_0000;

		let (StopSender, StopReceiver) = std::sync::mpsc::channel::<()>();

		let Thread = Hosted::Execution::Spawn::Thread(
			"land-power-save-blocker",
			0,
			move || {
				unsafe {
					SetThreadExecutionState(
						ES_CONTINUOUS
							| {
								let Eliminated: u32 = 0x0000_0001;

								Eliminated
							}
							| {
								let Eliminated: u32 = 0x0000_0002;

								Eliminated
							},
					);
				}

				loop {
					match StopReceiver
						.recv_timeout(std::time::Duration::from_millis(250))
					{
						Ok(()) => break,

						Err(
							std::sync::mpsc::RecvTimeoutError::Disconnected,
						) => break,

						Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
							continue;
						},
					}
				}

				// Restore the thread's default execution state.
				unsafe {
					SetThreadExecutionState(ES_CONTINUOUS);
				}
			},
		)
		.map_err(|Error| {
			format!(
				"startPowerSaveBlocker: execution-state thread failed to \
					 start: {Error}"
			)
		})?;

		let ID = super::NextBlocker::Const
			.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

		let mut Guard = match super::Table::Fn().lock() {
			Ok(Guard) => Guard,

			Err(Poisoned) => Poisoned.into_inner(),
		};

		super::Prune::Fn(&mut Guard);

		Guard.push((ID, super::Blocker::Thread { Stop: StopSender, Thread }));

		Ok(json!(ID))
	}

	#[cfg(not(any(
		target_os = "macos",
		target_os = "linux",
		target_os = "windows"
	)))]
	{
		Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"NativeHost:PowerSaveBlocker",
			),
		)
	}
}

use std::sync::{Mutex, OnceLock};

use serde_json::{Value, json};
