//! # LibraryMountain::RunTime::Shutdown::ShutdownCocoonWithRetry: Cocoon shutdown
//!
//! ## Contract
//!
//! - `ShutdownCocoonWithRetry() -> Result<(), Error_Common::Enum>`: sends
//!   `$shutdown` to sidecar `cocoon-main` over the IPC provider up to 3
//!   attempts, waiting 1 s between failed sends. The notification is
//!   fire-and-forget: a delivered send only means Cocoon accepted the frame,
//!   not that the extension host has exited.
//! - `MUST` mark the current exit deliberate (`Lifecycle::SuppressRestart::Fn`)
//!   before sending so the health monitor records the exit without scheduling a
//!   respawn.
//! - After a delivered send, `MUST` wait up to 8 s for the Cocoon child to exit
//!   (polling `Lifecycle::PollCocoonExit::Fn` / `State::GetCocoonPID::Fn` /
//!   `State::Last_Exit::Fn` every 100 ms). `Lifecycle::PollCocoonExit::Fn`
//!   checks the child directly, so detection does not wait for the health
//!   monitor's 5 s tick; the budget still covers the vanilla ext-host
//!   termination budget (5 s for extension locks + `_deactivateAll`) and the
//!   Cocoon exit gate's storage flush (1.5 s).
//! - `MUST` mark the Vine client shutting down and call
//!   `CocoonManagement::Lifecycle::HardKillCocoon::Fn` after the wait, even
//!   when the graceful notification fails. `HardKillCocoon::Fn` itself only
//!   sends SIGKILL when the child is still alive, so a graceful exit is never
//!   hard-killed; the hard-kill cleanup runs only when the 8 s budget expires
//!   (or the send failed and no graceful path exists), and SIGKILLs only a
//!   still-alive child.
//! - When the exit was observed before the budget, `MUST` call
//!   `Lifecycle::HardKillCocoon::Fn` again after a 1.25 s settle delay as a
//!   defensive reap for a restart that was already queued before
//!   `SuppressRestart` took effect; the suppression flag makes a new respawn
//!   unlikely.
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
//! - Exit observation is polled at 100 ms through
//!   `Lifecycle::PollCocoonExit::Fn`, not awaited as a future on the child
//!   handle. A health-monitor restart that was already sent on the restart
//!   channel before `SuppressRestart` is dropped by `SpawnRestartHandler`'s
//!   re-check, but a launch already in progress can still complete; the settle
//!   reap covers that window.

mod EmitExtHostPhase;

mod ExitPollMilliseconds;

mod GracefulExitBudgetMilliseconds;

mod RestartSettleMilliseconds;

mod SideCarIdentifier;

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
	) -> Result<(), Error_Common::ErrorCommon> {
		let IPCProvider: Arc<dyn IPC::Provider::IPCProviderTrait> =
			self.Environment.Require();

		// Mark this exit as deliberate before any frame is sent: a monitor
		// tick that races the send then records the exit without scheduling a
		// respawn.
		SuppressRestart::Fn().await;

		let MaximumAttempts = 3u32;

		let mut Attempts = 0u32;

		let mut GracefulOk = false;

		let mut LastError: Option<Error_Common::ErrorCommon> = None;

		// Whether a host was running before the notification; gates the Sky
		// lifecycle events so a no-host shutdown stays silent.
		let RunningBeforeSend = GetCocoonPID::Fn().is_some();

		if RunningBeforeSend {
			EmitExtHostPhase::Fn(
				&self.Environment.ApplicationHandle,
				"ShutdownRequested",
				false,
			);
		}

		while Attempts < MaximumAttempts {
			match IPCProvider
				.SendNotificationToSideCar(
					SideCarIdentifier::Const.to_string(),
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
		let InitialPID = GetCocoonPID::Fn();

		let InitialExit = Last_Exit::Fn();

		// A host that was running before the send and already has no PID
		// exited before the capture; the health monitor may have scheduled a
		// respawn, so the settle reap still applies.
		let mut ExitObserved =
			GracefulOk && RunningBeforeSend && InitialPID.is_none();

		if GracefulOk && InitialPID.is_some() {
			let Clock = Hosted::Time::System_Clock::System_Clock::New();

			let Deadline = Clock.Uptime().saturating_add(
				Duration::from_millis(GracefulExitBudgetMilliseconds::Const),
			);

			loop {
				// Check the stored child directly so an exit is observed on
				// the next 100 ms poll instead of the monitor's 5 s tick.
				// swallow-policy: justified: PollCocoonExit updates the exit
				// state; the PID/exit probes are authoritative
				let _ = PollCocoonExit::Fn().await;

				if GetCocoonPID::Fn() != InitialPID
					|| Last_Exit::Fn() != InitialExit
				{
					ExitObserved = true;

					break;
				}

				if Clock.Uptime() >= Deadline {
					break;
				}

				tokio::time::sleep(Duration::from_millis(
					ExitPollMilliseconds::Const,
				))
				.await;
			}

			if !ExitObserved {
				dev_log!(
					"lifecycle",
					"warn: [ApplicationRunTime] Cocoon did not exit within \
					 {} ms after $shutdown; forcing cleanup",
					GracefulExitBudgetMilliseconds::Const
				);
			}
		}

		let Forced = InitialPID.is_some() && !ExitObserved;

		// Mark the Vine gRPC client shutting down BEFORE the SIGKILL so any
		// background tokio task firing `SendNotification` after this flips
		// short-circuits instead of attempting a TCP connect to the dead
		// socket and logging a false-positive `Connection refused`.
		Vine::Client::Lifecycle::MarkShutdown::Fn();

		// `HardKillCocoon` is a no-op kill when the child already exited; it
		// only sends SIGKILL when the child is still alive, so hard-kill
		// happens only on timeout (or when the graceful send failed).
		HardKillCocoon::Fn().await;

		if ExitObserved {
			// The health monitor observed the graceful exit and schedules a
			// restart after a 1 s backoff. Reap a respawn that races the
			// remainder of shutdown.
			tokio::time::sleep(Duration::from_millis(
				RestartSettleMilliseconds::Const,
			))
			.await;

			HardKillCocoon::Fn().await;
		}

		if RunningBeforeSend {
			EmitExtHostPhase::Fn(
				&self.Environment.ApplicationHandle,
				"Exited",
				Forced,
			);
		}

		if GracefulOk {
			Ok(())
		} else {
			Err(LastError.unwrap_or_else(|| {
				Error_Common::ErrorCommon::Unknown {
					Description: "Failed to shutdown Cocoon after maximum \
					             retries"
						.to_string(),
				}
			}))
		}
	}
}

use std::{sync::Arc, time::Duration};

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::Provider::IPCProviderTrait as _,
};

use crate::{
	ProcessManagement::CocoonManagement::{
		Lifecycle::{HardKillCocoon, PollCocoonExit, SuppressRestart},
		State::{GetCocoonPID, Last_Exit},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
