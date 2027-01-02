//! # LibraryMountain::IPC::ReactorConformance::Providers::KindProactor::Cancel: provider-kind cancel-by-key and drop checks
//!
//! ## Contract
//!
//! - `Fn(Endpoint, Family)` builds the `"kind-cancel-by-key-and-drop"` check:
//!   a runtime with a five-second timeout submits a pending `Hover` operation;
//!   cancelling its key returns true, settles `Outcome::Cancelled`, eventually
//!   sets the drop flag and routes a `Cancelled` completion event with kind
//!   `Hover`, protocol `None`, method `$provideHover` and the operation key.
//! - Cancelling the already settled key is a no-op; dropping an armed second
//!   `Pending` cancels it cooperatively (its drop flag is eventually set),
//!   raising cancelled to 2 (operations cancelled 2) with ledger total 2,
//!   failed 2, delivered 0 and gaps 0.
//!
//! ## Limits
//!
//! - Cancellation is cooperative at await points; fake pending invokers only.

/// Builds the `kind-cancel-by-key-and-drop` provider conformance check.
pub fn Fn(Endpoint: &str, Family: &str) -> Conformance_Check {
	Verify("kind-cancel-by-key-and-drop", Endpoint, Family, || {
		Shared_Run(async {
			let Runtime = Runtime::New(
				Configuration::default()
					.With_Timeout(Duration::from_secs(5)),
			);

			let mut Completions = Runtime.Completions();

			let Dropped = Arc::new(AtomicBool::new(false));

			let Started = Arc::new(Semaphore::new(0));

			let Invoker = Pending_Invoker::Fn(
				Dropped.clone(),
				Started.clone(),
			);

			let Pending = Runtime
				.Submit(
					Kind_Invocation::Fn(
						ProviderType::DTOProviderType::Hover,
						"$provideHover",
					),
					Invoker,
				)
				.expect("admitted");

			let Key = Pending.Key();

			Started.acquire().await.expect("started").forget();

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

			assert_eq!(
				Event.kind,
				Some(ProviderType::DTOProviderType::Hover)
			);

			assert_eq!(Event.protocol, None);

			assert_eq!(Event.method, "$provideHover");

			assert_eq!(Event.key, Some(Key));

			// Cancelling an already settled key is a no-op.
			assert!(!Runtime.Cancel(Key).await);

			// Dropping an armed `Pending` cancels
			// cooperatively.
			let Dropped_Future =
				Arc::new(AtomicBool::new(false));

			let Started_Again = Arc::new(Semaphore::new(0));

			let Invoker2 = Pending_Invoker::Fn(
				Dropped_Future.clone(),
				Started_Again.clone(),
			);

			let Second = Runtime
				.Submit(
					Kind_Invocation::Fn(
						ProviderType::DTOProviderType::Hover,
						"$provideHover",
					),
					Invoker2,
				)
				.expect("second admitted");

			Started_Again
				.acquire()
				.await
				.expect("second started")
				.forget();

			drop(Second);

			Eventually::Fn(|| {
				Dropped_Future.load(Ordering::SeqCst)
			})
			.await;

			Eventually::Fn(|| {
				let Metrics = Runtime.Metrics();

				Metrics.cancelled.Value() == 2
					&& Metrics.operations.cancelled.Value() == 2
			})
			.await;

			let Metrics = Runtime.Metrics();

			assert_eq!(Metrics.cancelled.Value(), 2);

			assert_eq!(Metrics.operations.cancelled.Value(), 2);

			assert_eq!(Metrics.delivered.Value(), 0);

			let Report = Runtime.Ledger_Report();

			assert_eq!(Report.total, 2);

			assert_eq!(Report.failed, 2);

			assert_eq!(Report.delivered, 0);

			assert_eq!(Report.gaps, 0);
		});
	})
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

use Common::LanguageFeature::DTO::ProviderType;
use Reactor::Conformance::Check as Conformance_Check;
use tokio::sync::Semaphore;

use crate::Environment::Language::ReactorProviders::Proactor::{
	Config::Configuration,
	Outcome::Outcome,
	Runtime::Runtime,
};
use crate::IPC::ReactorConformance::Providers::Support::{
	Eventually,
	NextEvent,
	Invocation::{
		Kind as Kind_Invocation,
		Pending as Pending_Invoker,
	},
};
use crate::IPC::ReactorConformance::Runtime::Run as Shared_Run;
use crate::IPC::ReactorConformance::State::Check::Fn as Verify;
