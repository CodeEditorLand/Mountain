//! # LibraryMountain::RunTime::Shutdown::ShutdownCocoonWithRetry: Cocoon shutdown
//!
//! ## Contract
//!
//! - `ShutdownCocoonWithRetry() -> Result<(), Error_Common::Enum>`: sends
//!   `$shutdown` to sidecar `cocoon-main` over the IPC provider up to 3
//!   attempts, waiting 1 s between failed sends. The notification is
//!   fire-and-forget: a delivered send only means Cocoon accepted the frame,
//!   not that the extension host has exited.
//! - `MUST` mark the current exit deliberate (`SuppressRestart`) before sending
//!   so the health monitor records the exit without scheduling a respawn.
//! - After a delivered send, `MUST` wait up to 8 s for the Cocoon child to exit
//!   (polling `PollCocoonExit` / `GetCocoonPID` / `Last_Exit` every 100 ms).
//!   `PollCocoonExit` checks the child directly, so detection does not wait for
//!   the health monitor's 5 s tick; the budget still covers the vanilla
//!   ext-host termination budget (5 s for extension locks + `_deactivateAll`)
//!   and the Cocoon exit gate's storage flush (1.5 s).
//! - `MUST` mark the Vine client shutting down and call
//!   `CocoonManagement::HardKillCocoon` after the wait, even when the graceful
//!   notification fails. `HardKillCocoon` itself only sends SIGKILL when the
//!   child is still alive, so a graceful exit is never hard-killed; the
//!   hard-kill cleanup runs only when the 8 s budget expires (or the send
//!   failed and no graceful path exists), and SIGKILLs only a still-alive
//!   child.
//! - When the exit was observed before the budget, `MUST` call `HardKillCocoon`
//!   again after a 1.25 s settle delay as a defensive reap for a restart that
//!   was already queued before `SuppressRestart` took effect; the suppression
//!   flag makes a new respawn unlikely.
//! - When a Cocoon process was running, `MUST` emit `sky://exthost/debug-close`
//!   lifecycle phases `ShutdownRequested` before sending and `Exited` after
//!   cleanup (payload `{ phase, reason, sidecar, forced }`, where `forced`
//!   means the exit was not observed before the budget); emit failures are
//!   logged only.
//! - Refuses an exhausted graceful shutdown with the last `Error_Common::Enum`
//!   error (mechanism: `Result`). A delivered `$shutdown` returns `Ok(())` even
//!   when the post-budget cleanup had to force-terminate the child.
//!
//! ## Limits
//!
//! - Does not guarantee Cocoon exits from `$shutdown`: a stuck ext host is
//!   force-killed after the budget.
//! - Does not guarantee the `Unknown` fallback error is returned: the loop
//!   always runs at least once, so `LastError` is `Some` on failure.
//! - Exit observation is polled at 100 ms through `PollCocoonExit`, not awaited
//!   as a future on the child handle. A health-monitor restart that was already
//!   sent on the restart channel before `SuppressRestart` is dropped by
//!   `SpawnRestartHandler`'s re-check, but a launch already in progress can
//!   still complete; the settle reap covers that window.

use std::{sync::Arc, time::Duration};

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
};
use tauri::Emitter;

use crate::{
	ProcessManagement::CocoonManagement::{
		GetCocoonPID,
		HardKillCocoon,
		Last_Exit,
		PollCocoonExit,
		SuppressRestart,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Sidecar identifier Cocoon is registered under in the Vine pool.
const SideCarIdentifier:&str = "cocoon-main";

/// Ext-host deactivation budget (5 s) plus the Cocoon flush gate (1.5 s) and a
/// spawn/poll margin. Exit observation is polled directly through
/// `PollCocoonExit`, so the health-monitor tick is not part of this budget.
const GracefulExitBudgetMilliseconds:u64 = 8_000;

/// Interval between exit-observation polls.
const ExitPollMilliseconds:u64 = 100;

/// Wait that covers the health monitor's 1 s restart backoff after an observed
/// exit so a racing respawn is reaped before shutdown continues.
const RestartSettleMilliseconds:u64 = 1_250;

/// Emits one ext-host lifecycle phase on the existing
/// `sky://exthost/debug-close` channel; an emit failure is logged and never
/// fails shutdown.
fn EmitExtHostPhase<R:tauri::Runtime>(
	ApplicationHandle:&tauri::AppHandle<R>,

	Phase:&str,

	Forced:bool,
) {
	let Payload = serde_json::json!({
		"forced": Forced,
		"phase": Phase,
		"reason": "quit",
		"sidecar": SideCarIdentifier,
	});

	if let Err(Error) = ApplicationHandle
		.emit(SkyEvent::Enum::ExtHostDebugClose.AsStr(), Payload)
	{
		dev_log!(
			"lifecycle",
			"warn: [ApplicationRunTime] ext-host lifecycle emit failed: {}",
			Error
		);
	}
}

impl ApplicationRunTime {
	/// Sends `$shutdown` to Cocoon with up to 3 attempts, waits for the ext
	/// host's deactivation budget, marks the Vine client shutting down,
	/// force-terminates only a still-alive child, and reports the graceful
	/// outcome.
	///
	/// # Errors
	///
	/// Returns the last IPC error when no attempt succeeds.
	pub async fn ShutdownCocoonWithRetry(
		&self,
	) -> Result<(), Error_Common::Enum> {
		let IPCProvider:Arc<dyn IPC::Provider::Trait> =
			self.Environment.Require();

		// Mark this exit as deliberate before any frame is sent: a monitor
		// tick that races the send then records the exit without scheduling a
		// respawn.
		SuppressRestart().await;

		let MaximumAttempts = 3u32;

		let mut Attempts = 0u32;

		let mut GracefulOk = false;

		let mut LastError:Option<Error_Common::Enum> = None;

		// Whether a host was running before the notification; gates the Sky
		// lifecycle events so a no-host shutdown stays silent.
		let RunningBeforeSend = GetCocoonPID().is_some();

		if RunningBeforeSend {
			EmitExtHostPhase(
				&self.Environment.ApplicationHandle,
				"ShutdownRequested",
				false,
			);
		}

		while Attempts < MaximumAttempts {
			match IPCProvider
				.SendNotificationToSideCar(
					SideCarIdentifier.to_string(),
					"$shutdown".to_string(),
					serde_json::Value::Null,
				)
				.await
			{
				Ok(()) => {
					GracefulOk = true;

					break;
				},

				Err(Error) => {
					Attempts += 1;

					LastError = Some(Error.clone());

					if Attempts < MaximumAttempts {
						dev_log!(
							"lifecycle",
							"warn: [ApplicationRunTime] Cocoon shutdown \
							 attempt {} failed: {}. Retrying...",
							Attempts,
							Error
						);

						tokio::time::sleep(Duration::from_millis(1_000)).await;
					}
				},
			}
		}

		// Capture the running host AFTER the send loop so a crash/restart
		// during retries is not mistaken for the exit of the host that
		// accepted `$shutdown`.
		let InitialPID = GetCocoonPID();

		let InitialExit = Last_Exit();

		// A host that was running before the send and already has no PID
		// exited before the capture; the health monitor may have scheduled a
		// respawn, so the settle reap still applies.
		let mut ExitObserved =
			GracefulOk && RunningBeforeSend && InitialPID.is_none();

		if GracefulOk && InitialPID.is_some() {
			let Deadline = tokio::time::Instant::now()
				+ Duration::from_millis(GracefulExitBudgetMilliseconds);

			loop {
				// Check the stored child directly so an exit is observed on
				// the next 100 ms poll instead of the monitor's 5 s tick.
				let _ = PollCocoonExit().await;

				let CurrentPID = GetCocoonPID();

				let CurrentExit = Last_Exit();

				if CurrentPID != InitialPID || CurrentExit != InitialExit {
					ExitObserved = true;

					break;
				}

				if tokio::time::Instant::now() >= Deadline {
					break;
				}

				tokio::time::sleep(Duration::from_millis(ExitPollMilliseconds))
					.await;
			}

			if !ExitObserved {
				dev_log!(
					"lifecycle",
					"warn: [ApplicationRunTime] Cocoon did not exit within \
					 {} ms after $shutdown; forcing cleanup",
					GracefulExitBudgetMilliseconds
				);
			}
		}

		let Forced = InitialPID.is_some() && !ExitObserved;

		// Mark the Vine gRPC client shutting down BEFORE the SIGKILL so any
		// background tokio task firing `SendNotification` after this flips
		// short-circuits instead of attempting a TCP connect to the dead
		// socket and logging a false-positive `Connection refused`.
		Vine::Client::MarkShutdown::Fn();

		// `HardKillCocoon` is a no-op kill when the child already exited; it
		// only sends SIGKILL when the child is still alive, so hard-kill
		// happens only on timeout (or when the graceful send failed).
		HardKillCocoon().await;

		if ExitObserved {
			// The health monitor observed the graceful exit and schedules a
			// restart after a 1 s backoff. Reap a respawn that races the
			// remainder of shutdown.
			tokio::time::sleep(Duration::from_millis(
				RestartSettleMilliseconds,
			))
			.await;

			HardKillCocoon().await;
		}

		if RunningBeforeSend {
			EmitExtHostPhase(
				&self.Environment.ApplicationHandle,
				"Exited",
				Forced,
			);
		}

		if GracefulOk {
			Ok(())
		} else {
			Err(LastError.unwrap_or_else(|| {
				Error_Common::Enum::Unknown {
					Description:"Failed to shutdown Cocoon after maximum \
					             retries"
						.to_string(),
				}
			}))
		}
	}
}
