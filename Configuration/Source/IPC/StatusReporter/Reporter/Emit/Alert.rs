//! # Reporter::Emit::Alert: raise the health alert
//!
//! ## What this is
//!
//! Emits `ipc-health-alert` with a snapshot of `HealthMonitor::Struct` when
//! `Score` is below `Reporter::Alert::Threshold::Const`.
//!
//! `Emit` is the sink, `(event, payload) -> result`; `Reporter::Check::Health`
//! passes the Tauri handle's `emit`, the tests pass a listener that re-enters
//! the state.
//!
//! ## What it refuses
//!
//! - A guard held across the emit: Tauri delivers an event to Rust listeners on
//!   the emitting thread, so a listener that re-enters `health_monitor` would
//!   deadlock against this function's own guard. The snapshot is cloned under
//!   the guard, and the guard is dropped before `Emit` runs.

use std::sync::Mutex;

use crate::IPC::StatusReporter::{
	HealthMonitor::Struct as HealthMonitor,
	Reporter::Alert::Threshold::Const as Threshold,
};

pub(crate) fn Fn<F>(
	Monitor:&Mutex<HealthMonitor>,

	Score:f64,

	Emit:F,
) -> Result<(), String>
where
	F: Fn(&str, &HealthMonitor) -> Result<(), String>, {
	if Score >= Threshold {
		return Ok(());
	}

	let Alert:HealthMonitor = match Monitor.lock() {
		Ok(Guard) => Guard.clone(),

		Err(Error) => {
			return Err(format!("Failed to access health monitor: {}", Error));
		},
	};

	Emit("ipc-health-alert", &Alert)
}

#[cfg(test)]
mod Test {

	use std::{
		sync::{Arc, Mutex},
		time::Duration,
	};

	use crate::IPC::StatusReporter::HealthMonitor::Struct as HealthMonitor;

	/// An emit that holds the guard across the listener blocks forever, so the
	/// bound is what turns the hang into a failure instead of a stuck suite.
	const BOUND:Duration = Duration::from_secs(2);

	fn Monitor(Score:f64) -> Arc<Mutex<HealthMonitor>> {
		Arc::new(Mutex::new(HealthMonitor {
			health_score:Score,
			last_health_check:0,
			issues_detected:Vec::new(),
			recovery_attempts:0,
		}))
	}

	/// `ipc-health-alert` reaches the status reporter, which reads
	/// `health_monitor` to answer. Tauri delivers the event to listeners on the
	/// emitting thread, so the listener below runs inside `emit`; if the alert
	/// still holds that guard, both wait forever.
	#[tokio::test]
	async fn health_alert_survives_a_listener_that_reenters_the_guard() {
		let Monitor = Monitor(40.0);

		let Observer = Arc::clone(&Monitor);

		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		std::thread::spawn(move || {
			let Listener = Arc::clone(&Monitor);

			let Result =
				super::Fn(&Monitor, 40.0, |_Event, Alert:&HealthMonitor| {
					let Reentered = Listener.lock().expect("health monitor");

					let _ = Reentered.health_score;

					assert_eq!(Alert.health_score, 40.0);

					Ok(())
				});

			let _ = Sender.send(Result.is_ok());
		});

		let Emitted = tokio::time::timeout(BOUND, Receiver)
			.await
			.expect("health alert held health_monitor across emit")
			.expect("health alert thread panicked");

		assert!(Emitted);

		assert_eq!(Observer.lock().expect("health monitor").health_score, 40.0);
	}
}
