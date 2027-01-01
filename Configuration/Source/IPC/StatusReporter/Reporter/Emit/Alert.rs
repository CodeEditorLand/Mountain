//! # LibraryMountain::IPC::StatusReporter::Reporter::Emit::Alert: health alert emit
//!
//! ## Contract
//!
//! - `Fn<F>(&Mutex<HealthMonitor>, f64, F) -> Result<(), String>` where `F:
//!   Fn(&str, &HealthMonitor) -> Result<(), String>`: returns `Ok(())` without
//!   calling `Emit` when `Score >= Threshold`; otherwise clones the monitor
//!   under the lock, drops the guard and calls `Emit("ipc-health-alert",
//!   &Alert)`.
//! - `MUST` drop the health-monitor guard before `Emit` runs (mechanism: the
//!   clone is produced by a `match` arm and the guard is dropped before the
//!   call).
//! - Refuses a poisoned health-monitor lock (mechanism: `match` returns `Err`).
//!
//! ## Limits
//!
//! - No alert is emitted at or above the threshold.
//! - `Emit` errors are returned unchanged; this function does not log or retry.
//! - The payload is the whole `HealthMonitor` snapshot, not a filtered issue
//!   list.

/// Emits `ipc-health-alert` with a snapshot when `Score` is below the
/// threshold.
///
/// # Errors
/// Returns a string error when the health-monitor lock is poisoned or `Emit`
/// returns an error.
pub(crate) fn Fn<F>(
	Monitor: &Mutex<HealthMonitor>,

	Score: f64,

	Emit: F,
) -> Result<(), String>
where
	F: Fn(&str, &HealthMonitor) -> Result<(), String>, {
	if Score >= Threshold {
		return Ok(());
	}

	let Alert: HealthMonitor = match Monitor.lock() {
		Ok(Guard) => Guard.clone(),

		Err(Error) => {
			return Err(format!("Failed to access health monitor: {}", Error));
		},
	};

	Emit("ipc-health-alert", &Alert)
}

#[cfg(test)]
mod Test {
	//! Proves the alert drops the health-monitor guard before calling the
	//! emit sink; a re-entrant listener must finish within `Bound`.

	/// An emit that holds the guard across the listener blocks forever, so the
	/// bound is what turns the hang into a failure instead of a stuck suite.
	const Bound: Duration = Duration::from_secs(2);

	/// Builds a monitor with `health_score` set to `Score` and no issues.
	fn Monitor(Score: f64) -> Arc<Mutex<HealthMonitor>> {
		Arc::new(Mutex::new(HealthMonitor {
			health_score: Score,
			issues_detected: Vec::new(),
			last_health_check: 0,
			recovery_attempts: 0,
		}))
	}

	/// Proves a listener that re-enters `health_monitor` inside the emit sink
	/// finishes within `Bound` with the emitted score, so the alert guard is
	/// not held across `Emit`.
	#[tokio::test]
	async fn health_alert_survives_a_listener_that_reenters_the_guard() {
		let Monitor = Monitor(40.0);

		let Observer = Arc::clone(&Monitor);

		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		std::thread::spawn(move || {
			let Listener = Arc::clone(&Monitor);

			let Result =
				super::Fn(&Monitor, 40.0, |_Event, Alert: &HealthMonitor| {
					let Reentered = Listener.lock().expect("health monitor");

					let _ = Reentered.health_score;

					assert_eq!(Alert.health_score, 40.0);

					Ok(())
				});

			let _ = Sender.send(Result.is_ok());
		});

		assert!(
			tokio::time::timeout(Bound, Receiver)
				.await
				.expect("health alert held health_monitor across emit")
				.expect("health alert thread panicked")
		);

		assert_eq!(Observer.lock().expect("health monitor").health_score, 40.0);
	}

	use std::{
		sync::{Arc, Mutex},
		time::Duration,
	};

	use crate::IPC::StatusReporter::Health::HealthMonitor::HealthHealthMonitorRow as HealthMonitor;
}

use std::sync::Mutex;

use crate::IPC::StatusReporter::{
	Health::HealthMonitor::HealthHealthMonitorRow as HealthMonitor,
	Reporter::Alert::Threshold::Const as Threshold,
};
