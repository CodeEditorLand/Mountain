//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power::MonitorPowerEvents: power event poller

use std::sync::Arc;

use serde_json::json;

use super::PowerNotify::Register::Fn as Register;
use super::PowerNotify::Take::Fn as Take;
use super::PublishPowerSnapshot::Fn as PublishPowerSnapshot;

/// Polls the OS power state until the process exits. The first tick seeds the
/// snapshot silently; later ticks publish changes. Suspend/resume comes from
/// the OS notification callback where available (Windows) and otherwise from a
/// wall-clock gap larger than 45 s that the monotonic clock did not see (the
/// host slept between ticks).
pub(crate) async fn Fn(
	State:Arc<
		crate::ApplicationState::State::ApplicationState::Struct,
	>,
) {
	Register();

	let mut LastWall = std::time::SystemTime::now();

	let mut LastMono = std::time::Instant::now();

	let mut Interval = tokio::time::interval(std::time::Duration::from_secs(5));

	// Skip missed ticks after a host sleep instead of firing them in a burst;
	// the wall-clock gap above already reports suspend/resume once.
	Interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

	loop {
		Interval.tick().await;

		let Now = std::time::SystemTime::now();

		let MonoNow = std::time::Instant::now();

		let WallGap = Now.duration_since(LastWall).unwrap_or_default();

		let MonoGap = MonoNow.duration_since(LastMono);

		LastWall = Now;

		LastMono = MonoNow;

		let (OsSuspend, OsResume) = Take();

		// A machine suspend freezes the process, so the monotonic clock barely
		// advances while the wall clock jumps. A merely slow tick advances both
		// clocks together and is not reported as suspend/resume.
		let Inferred = WallGap > std::time::Duration::from_secs(45)
			&& MonoGap + std::time::Duration::from_secs(10) < WallGap;

		let Suspend = OsSuspend || Inferred;

		let Resume = OsResume || Inferred;

		if Suspend {
			let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
				"cocoon-main".to_string(),
				"ExtHostPower$onDidSuspend".to_string(),
				json!([]),
			)
			.await;
		}

		if Resume {
			let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
				"cocoon-main".to_string(),
				"ExtHostPower$onDidResume".to_string(),
				json!([]),
			)
			.await;
		}

		PublishPowerSnapshot(&State.Feature.MainThread.Services).await;
	}
}
