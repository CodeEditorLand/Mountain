//! # LibraryMountain::IPC::ReactorObservation::Test::UnifiedObservation: one observation per IPC call
//!
//! ## Contract
//!
//! - A native-only invocation (no coverage receipt published) is recorded once
//!   as `Route::Native` even when the dispatcher publishes an unmarked token.
//! - A command the coverage fallback handled is recorded once under its
//!   fallback route and fidelity: the fallback's own observation plus the
//!   wrapper's `Record::Invoke` consuming the receipt yields exactly one ledger
//!   observation.
//! - An unavailable fallback decision is recorded once as a structured gap
//!   (`Route::Unavailable`, `Fidelity::Incompatible`, `ResultKind::Gap`) and
//!   never writes the native failure rings.
//! - A failed fallback route is recorded once as failed under its own route and
//!   never as `NativeIPCFailed`.
//! - Concurrent native and fallback invocations on separate Tokio tasks each
//!   record exactly one observation and never consume another task's receipt.
//!
//! ## Limits
//!
//! - Exercises the invocation token, receipt and recording functions directly;
//!   no Tauri application, Cocoon sidecar or network is required.
//! - Serialized with the other module tests through `Serial`; per-surface and
//!   attributes assertions use unique synthetic command names.

use super::Serial;
use crate::IPC::ReactorObservation::{Invocation, Record, Snapshot};

/// Simulate one native-only dispatch: the spawned task never marks the token,
/// so publishing creates no receipt and the wrapper records the native arm.
async fn SimulateNative(Command: &str) {
	let Token = Invocation::Token::New(Command);

	let Scoped = Token.clone();

	assert!(
		tokio::spawn(async move {
			Invocation::Scope(Scoped, async {}).await;
		})
		.await
		.is_ok(),
		"native dispatch simulation must not panic"
	);

	Invocation::Publish(&Token);

	Record::Invoke(Command, true, None);
}

/// Simulate one fallback-handled dispatch: the spawned task records the
/// fallback outcome and marks the token, the caller publishes the receipt and
/// the wrapper then calls `Record::Invoke` exactly as the entry hook does.
#[cfg(feature = "ReactorCoverage")]
async fn SimulateFallback(
	Command: &str,

	Decision: Reactor::Coverage::Decision::Decision,

	Succeeded: bool,
) {
	let Token = Invocation::Token::New(Command);

	let OwnedCommand = Command.to_string();

	let Scoped = Token.clone();

	assert!(
		tokio::spawn(async move {
			Invocation::Scope(Scoped, async move {
				Record::Fallback(&OwnedCommand, Decision, false, Succeeded);

				Invocation::Mark(&OwnedCommand);
			})
			.await;
		})
		.await
		.is_ok(),
		"fallback dispatch simulation must not panic"
	);

	Invocation::Publish(&Token);

	// The wrapper hook always runs after the dispatcher returns; the receipt
	// must suppress its native observation.
	Record::Invoke(
		Command,
		Succeeded,
		(!Succeeded).then_some("secret token=abc123"),
	);
}

#[tokio::test]
async fn NativeOnlyCommandRecordedOnce() {
	let _Guard = Serial();

	let Command = "ReactorObservationTest:unified-native-once";

	let Before = Snapshot::Fn();

	let BeforeAttributes = Snapshot::Attributes();

	SimulateNative(Command).await;

	let After = Snapshot::Fn();

	assert_eq!(Snapshot::Attributes().total, BeforeAttributes.total + 1);

	assert!(After.total >= Before.total + 1);

	let (_, Stats) = After
		.endpoints
		.iter()
		.find(|(Name, _)| Name == Command)
		.expect("native surface retained");

	assert_eq!(Stats.observations, 1);

	assert_eq!(Stats.delivered, 1);

	let Attributes =
		Record::SpanAttributes(Command).expect("native attributes retained");

	assert_eq!(Attributes.route, Reactor::Routing::Route::Route::Native);

	assert_eq!(Attributes.result, Reactor::Routing::ResultKind::ResultKind::Delivered);

	assert!(!Attributes.notification);

	#[cfg(feature = "ReactorParity")]
	assert_eq!(Attributes.implementation, "coverage:native");

	#[cfg(not(feature = "ReactorParity"))]
	assert_eq!(Attributes.implementation, "native:ipc");
}

#[cfg(feature = "ReactorCoverage")]
#[tokio::test]
async fn FallbackDiscardRecordedOnceWithFallbackRoute() {
	use Reactor::Coverage::Decision::Decision;
	use Reactor::Routing::Fidelity::Fidelity;
	use Reactor::Routing::ResultKind::ResultKind;
	use Reactor::Routing::Route::Route;

	let _Guard = Serial();

	let Command = "ReactorObservationTest:unified-fallback-discard";

	let Before = Snapshot::Fn();

	let BeforeAttributes = Snapshot::Attributes();

	SimulateFallback(Command, Decision::DiscardAck, true).await;

	let After = Snapshot::Fn();

	assert_eq!(Snapshot::Attributes().total, BeforeAttributes.total + 1);

	assert!(After.total >= Before.total + 1);

	assert!(After.degraded >= Before.degraded + 1);

	let (_, Stats) = After
		.endpoints
		.iter()
		.find(|(Name, _)| Name == Command)
		.expect("fallback surface retained");

	assert_eq!(Stats.observations, 1);

	assert_eq!(Stats.degraded, 1);

	assert_eq!(Stats.delivered, 0);

	assert_eq!(Stats.best_fidelity, Fidelity::Degraded);

	let Attributes =
		Record::SpanAttributes(Command).expect("fallback attributes retained");

	assert_eq!(Attributes.route, Route::DiscardAck);

	assert_eq!(Attributes.fidelity, Fidelity::Degraded);

	assert_eq!(Attributes.result, ResultKind::Degraded);

	assert_eq!(Attributes.implementation, "coverage:discard");

	assert!(!Attributes.notification);

	assert!(!Attributes.IsParity());

	assert!(Attributes.Labels().contains(&("ipc.route", "DiscardAck")));

	assert!(Attributes.Labels().contains(&("ipc.fidelity", "Degraded")));
}

#[cfg(feature = "ReactorCoverage")]
#[tokio::test]
async fn FallbackAliasFailureRecordedOnce() {
	use Reactor::Coverage::Decision::Decision;
	use Reactor::Routing::Fidelity::Fidelity;
	use Reactor::Routing::ResultKind::ResultKind;
	use Reactor::Routing::Route::Route;

	let _Guard = Serial();

	let Command = "ReactorObservationTest:unified-fallback-alias";

	let Before = Snapshot::Fn();

	let BeforeAttributes = Snapshot::Attributes();

	SimulateFallback(Command, Decision::Alias("file"), false).await;

	let After = Snapshot::Fn();

	assert_eq!(Snapshot::Attributes().total, BeforeAttributes.total + 1);

	assert!(After.failed >= Before.failed + 1);

	// A fallback failure is not a native failure: the native-only failure gap
	// ring and failure ring must not grow.
	assert_eq!(After.failure_gaps, Before.failure_gaps);

	assert_eq!(After.failures.len(), Before.failures.len());

	let (_, Stats) = After
		.endpoints
		.iter()
		.find(|(Name, _)| Name == Command)
		.expect("fallback surface retained");

	assert_eq!(Stats.observations, 1);

	assert_eq!(Stats.failed, 1);

	assert_eq!(Stats.delivered, 0);

	assert_eq!(Stats.best_fidelity, Fidelity::Unverified);

	let Attributes =
		Record::SpanAttributes(Command).expect("fallback attributes retained");

	assert_eq!(Attributes.route, Route::Alias("file"));

	assert_eq!(Attributes.fidelity, Fidelity::Unverified);

	assert_eq!(Attributes.result, ResultKind::Failed);

	assert_eq!(Attributes.implementation, "file");

	assert!(!Attributes.IsParity());
}

#[cfg(feature = "ReactorCoverage")]
#[tokio::test]
async fn UnavailableGapRecordedOnce() {
	use Reactor::Coverage::Decision::Decision;
	use Reactor::Routing::Fidelity::Fidelity;
	use Reactor::Routing::ResultKind::ResultKind;
	use Reactor::Routing::Route::Route;

	let _Guard = Serial();

	let Command = "ReactorObservationTest:unified-unavailable-gap";

	let Before = Snapshot::Fn();

	let BeforeAttributes = Snapshot::Attributes();

	SimulateFallback(Command, Decision::Unavailable, false).await;

	let After = Snapshot::Fn();

	assert_eq!(Snapshot::Attributes().total, BeforeAttributes.total + 1);

	assert!(After.gaps >= Before.gaps + 1);

	assert_eq!(After.failure_gaps, Before.failure_gaps);

	assert_eq!(After.failures.len(), Before.failures.len());

	let (_, Stats) = After
		.endpoints
		.iter()
		.find(|(Name, _)| Name == Command)
		.expect("gap surface retained");

	assert_eq!(Stats.observations, 1);

	assert_eq!(Stats.gaps, 1);

	assert_eq!(Stats.failed, 0);

	assert_eq!(Stats.delivered, 0);

	assert_eq!(Stats.best_fidelity, Fidelity::Incompatible);

	let Attributes =
		Record::SpanAttributes(Command).expect("gap attributes retained");

	assert_eq!(Attributes.route, Route::Unavailable);

	assert_eq!(Attributes.fidelity, Fidelity::Incompatible);

	assert_eq!(Attributes.result, ResultKind::Gap);

	assert_eq!(Attributes.implementation, "");

	assert!(!Attributes.IsParity());

	assert!(Attributes.Labels().contains(&("ipc.result", "Gap")));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ConcurrentCallsAreRecordedOnce() {
	let _Guard = Serial();

	let Before = Snapshot::Fn();

	let BeforeAttributes = Snapshot::Attributes();

	let mut Tasks = Vec::new();

	for Index in 0..16usize {
		let Command =
			format!("ReactorObservationTest:unified-concurrent-{Index}");

		Tasks.push(tokio::spawn(async move {
			let Token = Invocation::Token::New(&Command);

			let OwnedCommand = Command.clone();

			let Fallback = Index % 2 == 0;

			let Scoped = Token.clone();

			assert!(
				tokio::spawn(async move {
					Invocation::Scope(Scoped, async move {
						#[cfg(feature = "ReactorCoverage")]
						{
							if Fallback {
								Record::Fallback(
									&OwnedCommand,
									Reactor::Coverage::Decision::Decision::DiscardAck,
									false,
									true,
								);

								Invocation::Mark(&OwnedCommand);
							}
						}

						#[cfg(not(feature = "ReactorCoverage"))]
						{
							let _ = &OwnedCommand;

							let _ = Fallback;
						}
					})
					.await;
				})
				.await
				.is_ok()
			);

			Invocation::Publish(&Token);

			Record::Invoke(&Command, true, None);

			Command
		}));
	}

	let mut Commands = Vec::new();

	for Task in Tasks {
		Commands.push(Task.await.expect("concurrent invocation task"));
	}

	let After = Snapshot::Fn();

	assert_eq!(
		Snapshot::Attributes().total,
		BeforeAttributes.total + Commands.len() as u64
	);

	assert!(After.total >= Before.total + Commands.len() as u64);

	for Command in &Commands {
		let (_, Stats) = After
			.endpoints
			.iter()
			.find(|(Name, _)| Name == Command)
			.expect("concurrent surface retained");

		assert_eq!(
			Stats.observations, 1,
			"surface {Command} must be recorded once"
		);

		assert_eq!(
			Stats.delivered + Stats.degraded + Stats.failed + Stats.gaps,
			1
		);
	}
}