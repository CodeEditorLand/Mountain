//! # LibraryMountain::IPC::ReactorConformance::State::LifecyclePhase: lifecycle-phase reactor checks
//!
//! ## Contract
//!
//! - With `ReactorLifecycle`, exercises the default `Starting` phase, monotonic
//!   `SetPhase`, typed `Advance` transitions, synchronous `GetPhase`, snapshot
//!   immutability, clone sharing and `PhaseNotify` wake-ups through the real
//!   `LifecyclePhase` handle, plus the phase label mapping.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.
//! - The notify check waits up to 100 ms to prove an ignored phase does not
//!   wake a registered waiter and up to one second for a forward transition to
//!   wake it, keeping timing bounds generous for slow machines.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `LifecyclePhase` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorLifecycle")]
	{
		use std::{sync::Arc, time::Duration};

		use crate::{
			ApplicationState::State::FeatureState::Runtime::LifecyclePhase::{
				Phase::Label as PhaseLabel,
				Reactor::Handle::Handle as LifecycleHandle,
				RuntimeLifecyclePhaseRow as Lifecycle,
			},
			IPC::ReactorConformance::Runtime::Run,
			Lifecycle::{Eventually, Ready, Restored, Starting},
		};

		use super::Check::Fn as Verify;

		let Family = "LifecyclePhase";

		let GetPhase = "LifecyclePhase::GetPhase";

		let SetPhase = "LifecyclePhase::SetPhase";

		let Advance = "LifecyclePhase::Advance";

		let PhaseNotify = "LifecyclePhase::PhaseNotify";

		let Snapshot = "LifecyclePhase::Snapshot";

		let Phase = "LifecyclePhase::Phase";

		Suite::new(
			"State::LifecyclePhase",

			Family,

			vec![
				Verify("default-starts-at-starting", GetPhase, Family, || {
					let State = Lifecycle::default();

					assert_eq!(State.GetPhase(), Starting);

					// The generated phases are ordered so forward requests
					// exist between every adjacent pair.
					assert!(Starting < Ready);

					assert!(Ready < Restored);

					assert!(Restored < Eventually);

					let Clone = State.clone();

					assert_eq!(Clone.GetPhase(), Starting);
				}),

				Verify("monotonic-forward-only", SetPhase, Family, || {
					let State = Lifecycle::default();

					Run(async {
						// An equal request at the initial phase is ignored.
						State.SetPhase(Starting).await;

						assert_eq!(State.GetPhase(), Starting);

						State.SetPhase(Ready).await;

						assert_eq!(State.GetPhase(), Ready);

						// Lower and equal requests never move the phase back.
						State.SetPhase(Starting).await;

						assert_eq!(State.GetPhase(), Ready);

						State.SetPhase(Ready).await;

						assert_eq!(State.GetPhase(), Ready);

						State.SetPhase(Restored).await;

						assert_eq!(State.GetPhase(), Restored);

						State.SetPhase(Ready).await;

						assert_eq!(State.GetPhase(), Restored);

						State.SetPhase(Eventually).await;

						assert_eq!(State.GetPhase(), Eventually);

						State.SetPhase(Restored).await;

						assert_eq!(State.GetPhase(), Eventually);

						// Clones share the same phase and actor.
						let Clone = State.clone();

						// A phase above the generated consts is still forward
						// and is kept.
						Clone.SetPhase(Eventually + 1).await;

						assert_eq!(State.GetPhase(), Eventually + 1);

						State.SetPhase(Eventually).await;

						assert_eq!(State.GetPhase(), Eventually + 1);
					});
				}),

				Verify(
					"reports-only-forward-transitions",

					Advance,

					Family,

					|| {
						let Handle = LifecycleHandle::new();

						Run(async {
							assert_eq!(Handle.Phase(), Starting);

							assert!(Handle.Advance(Starting).await.is_none());

							assert_eq!(Handle.Phase(), Starting);

							let First = Handle
								.Advance(Ready)
								.await
								.expect("forward transition");

							assert_eq!(First.Previous, Starting);

							assert_eq!(First.Current, Ready);

							assert_eq!(Handle.Phase(), Ready);

							assert!(Handle.Advance(Starting).await.is_none());

							assert!(Handle.Advance(Ready).await.is_none());

							assert_eq!(Handle.Phase(), Ready);

							let Second = Handle
								.Advance(Restored)
								.await
								.expect("forward transition");

							assert_eq!(Second.Previous, Ready);

							assert_eq!(Second.Current, Restored);

							let Third = Handle
								.Advance(Eventually)
								.await
								.expect("forward transition");

							assert_eq!(Third.Previous, Restored);

							assert_eq!(Third.Current, Eventually);

							assert_eq!(Handle.Phase(), Eventually);

							assert!(Handle.Advance(Ready).await.is_none());

							assert_eq!(Handle.Phase(), Eventually);
						});
					},
				),

				Verify(
					"wakes-waiters-only-on-forward-transition",

					PhaseNotify,

					Family,

					|| {
						let State = Lifecycle::default();

						Run(async {
							let Notify = State.PhaseNotify.clone();

							let mut Waiter = std::pin::pin!(Notify.notified());

							// Register before any write; `notify_waiters`
							// stores no permit for later waiters.
							Waiter.as_mut().enable();

							// An ignored (lower/equal) phase must not wake the
							// waiter.
							assert!(
								tokio::time::timeout(
									Duration::from_millis(100),

									&mut Waiter
								)
								.await
								.is_err(),

								"ignored phase must not wake PhaseNotify waiters"
							);

							State.SetPhase(Ready).await;

							tokio::time::timeout(
								Duration::from_secs(1),

								&mut Waiter,
							)
							.await
							.expect(
								"forward transition must wake the registered \
								 waiter",
							);

							assert_eq!(State.GetPhase(), Ready);

							// A fresh waiter registered after the advance is
							// woken by the next forward transition only.
							let Notify = State.PhaseNotify.clone();

							let mut Second = std::pin::pin!(Notify.notified());

							Second.as_mut().enable();

							State.SetPhase(Ready).await;

							assert!(
								tokio::time::timeout(
									Duration::from_millis(100),

									&mut Second
								)
								.await
								.is_err(),

								"equal phase must not wake PhaseNotify waiters"
							);

							State.SetPhase(Restored).await;

							tokio::time::timeout(
								Duration::from_secs(1),

								&mut Second,
							)
							.await
							.expect(
								"second forward transition must wake the waiter",
							);

							assert_eq!(State.GetPhase(), Restored);
						});
					},
				),

				Verify(
					"snapshots-are-immutable-and-clones-share",

					Snapshot,

					Family,

					|| {
						let State = LifecycleHandle::new();

						Run(async {
							assert_eq!(State.Phase(), Starting);

							let Initial = State.Snapshot();

							assert_eq!(Initial.Phase, Starting);

							State.SetPhase(Ready).await;

							assert_eq!(State.Phase(), Ready);

							// The previously published snapshot stays
							// immutable.
							assert_eq!(Initial.Phase, Starting);

							let ReadySnapshot = State.Snapshot();

							assert_eq!(ReadySnapshot.Phase, Ready);

							assert_eq!(
								State.Read(|Snapshot| Snapshot.Phase),

								Ready
							);

							// Clones share the same snapshot and actor.
							let Clone = State.clone();

							Clone.SetPhase(Restored).await;

							assert_eq!(State.Phase(), Restored);

							assert_eq!(State.Snapshot().Phase, Restored);

							assert_eq!(Initial.Phase, Starting);

							assert_eq!(ReadySnapshot.Phase, Ready);

							// The notify object is shared by every clone of
							// the handle.
							let Notify = State.Notify();

							assert!(Arc::ptr_eq(&Notify, &State.Notify()));

							assert!(Arc::ptr_eq(&Notify, &Clone.Notify()));
						});
					},
				),

				Verify(
					"labels-known-and-unknown-phases",

					Phase,

					Family,

					|| {
						assert_eq!(PhaseLabel(Starting), "Starting");

						assert_eq!(PhaseLabel(Ready), "Ready");

						assert_eq!(PhaseLabel(Restored), "Restored");

						assert_eq!(PhaseLabel(Eventually), "Eventually");

						assert_eq!(PhaseLabel(0), "Unknown");

						assert_eq!(PhaseLabel(Eventually + 1), "Unknown");

						assert_eq!(PhaseLabel(u8::MAX), "Unknown");
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorLifecycle"))]
	{
		Unsupported(
			"State::LifecyclePhase",

			"LifecyclePhase",

			"ReactorLifecycle",
		)
	}
}
