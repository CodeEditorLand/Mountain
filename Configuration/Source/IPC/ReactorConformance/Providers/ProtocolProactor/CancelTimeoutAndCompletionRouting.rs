//! # LibraryMountain::IPC::ReactorConformance::Providers::ProtocolProactor::CancelTimeoutAndCompletionRouting: protocol cancellation, timeout and completion routing checks
//!
//! ## Contract
//!
//! - `Fn(Endpoint, Family)` builds the
//!   `"protocol-cancel-timeout-and-completion-routing"` check: a pending
//!   submitted protocol operation for `ExtHostAuthentication` `$getSession` is
//!   cancelled by key, settles `Outcome::Cancelled`, drops its future and
//!   routes a `Cancelled` completion event with kind `None`, protocol
//!   `ExtHostAuthentication`, method `$getSession` and the operation key;
//!   metrics report cancelled 1 (operations cancelled 1), delivered 0, gaps 0,
//!   ledger total 1 and failed 1.
//! - A second runtime with an 80 ms timeout times out a pending
//!   `ExtHostComments` `$provideCommentingRanges` invocation with
//!   `Outcome::TimedOut`, sets its drop flag, reports timed_out 1 (operations
//!   timed_out 1) and ledger total 1 and failed 1, and routes a `TimedOut`
//!   completion event with kind `None`, protocol `ExtHostComments`, method
//!   `$provideCommentingRanges` and a key.
//!
//! ## Limits
//!
//! - Cancellation is cooperative at await points; fake invokers only and no
//!   sidecar, gRPC connection or live extension host.

/// Builds the `protocol-cancel-timeout-and-completion-routing` provider conformance check.
pub fn Fn(Endpoint: &str, Family: &str) -> Conformance_Check {
	Verify("protocol-cancel-timeout-and-completion-routing", Endpoint, Family, || {
		Shared_Run(async {
			let Runtime = Runtime::New(
				Configuration::default()
					.With_Timeout(Duration::from_secs(5)),
			);

			let mut Completions = Runtime.Completions();

			let Dropped = Arc::new(AtomicBool::new(false));

			let Started = Arc::new(Semaphore::new(0));

			let Invoker:ProtocolInvoker = {
				let Dropped = Dropped.clone();

				let Started = Started.clone();

				Arc::new(
					move |_invocation:ProtocolInvocation| -> InvokerFuture {
						let Dropped = Dropped.clone();

						let Started = Started.clone();

						Box::pin(async move {
							let _Guard = DropFlag::Struct(Dropped);

							Started.add_permits(1);

							std::future::pending::<
								Result<Value, ProviderError>,
							>()
							.await
						})
					},
				)
			};

			let Pending = Runtime
				.Submit_Protocol(
					Protocol_Invocation::Fn(
						"ExtHostAuthentication",
						"$getSession",
					),
					Invoker,
				)
				.expect("protocol admitted");

			let Key = Pending.Key();

			Started
				.acquire()
				.await
				.expect("invoker started")
				.forget();

			assert!(Runtime.Cancel(Key).await);

			assert_eq!(
				Pending.Wait().await,
				Outcome::Cancelled
			);

			Eventually::Fn(|| Dropped.load(Ordering::SeqCst)).await;

			Eventually::Fn(|| {
				let Metrics = Runtime.Metrics();

				let Ledger = Runtime.Ledger_Report();

				Metrics.cancelled.Value() == 1
					&& Metrics.operations.cancelled.Value() == 1
					&& Ledger.total == 1
					&& Ledger.failed == 1
			})
			.await;

			let Event = NextEvent::Fn(&mut Completions).await;

			assert_eq!(Event.outcome, Outcome::Cancelled);

			assert_eq!(Event.kind, None);

			assert_eq!(
				Event.protocol.as_deref(),
				Some("ExtHostAuthentication")
			);

			assert_eq!(Event.method, "$getSession");

			assert_eq!(Event.key, Some(Key));

			let Metrics = Runtime.Metrics();

			assert_eq!(Metrics.cancelled.Value(), 1);

			assert_eq!(Metrics.operations.cancelled.Value(), 1);

			assert_eq!(Metrics.delivered.Value(), 0);

			assert_eq!(Metrics.gaps.Value(), 0);

			let Report = Runtime.Ledger_Report();

			assert_eq!(Report.total, 1);

			assert_eq!(Report.failed, 1);

			assert_eq!(Report.gaps, 0);

			// Protocol timeout settles `TimedOut` and routes a
			// completion carrying the protocol key.
			let Timed_Runtime = Runtime::New(
				Configuration::default()
					.With_Timeout(Duration::from_millis(80)),
			);

			let mut Timed_Completions =
				Timed_Runtime.Completions();

			let Timed_Dropped =
				Arc::new(AtomicBool::new(false));

			let Timed_Invoker:ProtocolInvoker = {
				let Timed_Dropped = Timed_Dropped.clone();

				Arc::new(
					move |_invocation:ProtocolInvocation| -> InvokerFuture {
						let Timed_Dropped = Timed_Dropped.clone();

						Box::pin(async move {
							let _Guard = DropFlag::Struct(Timed_Dropped);

							std::future::pending::<
								Result<Value, ProviderError>,
							>()
							.await
						})
					},
				)
			};

			let Settled = Timed_Runtime
				.Invoke_Protocol(
					Protocol_Invocation::Fn(
						"ExtHostComments",
						"$provideCommentingRanges",
					),
					Timed_Invoker,
				)
				.await;

			assert_eq!(Settled, Outcome::TimedOut);

			Eventually::Fn(|| Timed_Dropped.load(Ordering::SeqCst))
				.await;

			Eventually::Fn(|| {
				let Metrics = Timed_Runtime.Metrics();

				let Ledger = Timed_Runtime.Ledger_Report();

				Metrics.timed_out.Value() == 1
					&& Metrics.operations.timed_out.Value() == 1
					&& Ledger.total == 1
					&& Ledger.failed == 1
			})
			.await;

			let Event =
				NextEvent::Fn(&mut Timed_Completions).await;

			assert_eq!(Event.outcome, Outcome::TimedOut);

			assert_eq!(Event.kind, None);

			assert_eq!(
				Event.protocol.as_deref(),
				Some("ExtHostComments")
			);

			assert_eq!(
				Event.method,
				"$provideCommentingRanges"
			);

			assert!(Event.key.is_some());

			assert_eq!(
				Timed_Runtime.Metrics().operations.timed_out.Value(),
				1
			);
		});
	})
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

use Reactor::Conformance::Check as Conformance_Check;
use serde_json::Value;
use tokio::sync::Semaphore;

use crate::Environment::Language::ReactorProviders::Proactor::{
	Config::Configuration,
	Invocation::{
		InvokerFuture,
		ProtocolInvocation,
		ProtocolInvoker,
	},
	Outcome::{
		Outcome,
		ProviderError,
	},
	Runtime::Runtime,
};
use crate::IPC::ReactorConformance::Providers::Support::{
	DropFlag,
	Eventually,
	NextEvent,
	Invocation::Protocol as Protocol_Invocation,
};
use crate::IPC::ReactorConformance::Runtime::Run as Shared_Run;
use crate::IPC::ReactorConformance::State::Check::Fn as Verify;
