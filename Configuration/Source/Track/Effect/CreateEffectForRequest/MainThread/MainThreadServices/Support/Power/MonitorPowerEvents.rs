//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power::MonitorPowerEvents: power event poller

/// Polls the OS power state until the process exits. The first tick seeds the
/// snapshot silently; later ticks publish changes. Suspend/resume comes from
/// the OS notification callback where available (Windows) and otherwise from a
/// wall-clock gap larger than 45 s that the monotonic clock did not see (the
/// host slept between ticks).
pub(crate) async fn Fn(
	State: Arc<
		crate::ApplicationState::State::ApplicationState::StateApplicationState,
	>,
) {
	Register();

	let Clock = Hosted::Time::System_Clock::System_Clock::New();

	let mut LastWall = Clock.Wall_Millis();

	let mut LastMono = Clock.Uptime();

	let mut Interval = tokio::time::interval(std::time::Duration::from_secs(5));

	// Skip missed ticks after a host sleep instead of firing them in a burst;
	// the wall-clock gap above already reports suspend/resume once.
	Interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

	loop {
		Interval.tick().await;

		let Now = Clock.Wall_Millis();

		let MonoNow = Clock.Uptime();

		let WallGap =
			std::time::Duration::from_millis(Now.saturating_sub(LastWall));

		let MonoGap = MonoNow.saturating_sub(LastMono);

		LastWall = Now;

		LastMono = MonoNow;

		let (OSSuspend, OSResume) = Take();

		// A machine suspend freezes the process, so the monotonic clock barely
		// advances while the wall clock jumps. A merely slow tick advances both
		// clocks together and is not reported as suspend/resume.
		let Inferred = WallGap > std::time::Duration::from_secs(45)
			&& MonoGap + std::time::Duration::from_secs(10) < WallGap;

		let Suspend = OSSuspend || Inferred;

		let Resume = OSResume || Inferred;

		if Suspend {
			#[cfg(feature = "ReactorBestEffort")]
			{
				crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
					"cocoon-main",

					&("ExtHostPower$onDidSuspend".to_string()),

					json!([]),
				);
			}

			#[cfg(not(feature = "ReactorBestEffort"))]
			{
				match Vine::Client::Dispatch::SendNotification::Fn(
					"cocoon-main".to_string(),
					"ExtHostPower$onDidSuspend".to_string(),
					json!([]),
				)
				.await
				{
					Ok(()) => {},

					Err(Error) => {
						crate::dev_log!(
							"ipc",
							"warn: [SkyEmit] Cocoon notification failed: {:?}",
							Error
						);
					},
				}
			}
		}

		if Resume {
			#[cfg(feature = "ReactorBestEffort")]
			{
				crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
					"cocoon-main",

					&("ExtHostPower$onDidResume".to_string()),

					json!([]),
				);
			}

			#[cfg(not(feature = "ReactorBestEffort"))]
			{
				match Vine::Client::Dispatch::SendNotification::Fn(
					"cocoon-main".to_string(),
					"ExtHostPower$onDidResume".to_string(),
					json!([]),
				)
				.await
				{
					Ok(()) => {},

					Err(Error) => {
						crate::dev_log!(
							"ipc",
							"warn: [SkyEmit] Cocoon notification failed: {:?}",
							Error
						);
					},
				}
			}
		}

		PublishPowerSnapshot(&State.Feature.MainThread.Services).await;
	}
}

use std::sync::Arc;

use serde_json::json;

use super::{
	PowerNotify::{Register::Fn as Register, Take::Fn as Take},
	PublishPowerSnapshot::Fn as PublishPowerSnapshot,
};
