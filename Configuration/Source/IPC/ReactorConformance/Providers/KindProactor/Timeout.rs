//! # LibraryMountain::IPC::ReactorConformance::Providers::KindProactor::Timeout: provider-kind timeout and cancellation checks
//!
//! ## Contract
//!
//! - `Fn(Endpoint, Family)` builds the `"kind-timeout-cancels-provider-future"`
//!   check: a runtime with an 80 ms timeout drops the pending provider future,
//!   settles `Outcome::TimedOut` within a loose two-second wall-clock bound,
//!   eventually sets the drop flag, and routes a `TimedOut` completion event
//!   for `Hover` with protocol `None`, method `$provideHover` and a key.
//! - Metrics and ledger report timed_out 1 (operations timed_out 1), ledger
//!   total 1 and failed 1, delivered 0 and gaps 0.
//!
//! ## Limits
//!
//! - Uses a fake pending invoker and a system clock bound only; no sidecar or
//!   extension host is involved.

/// Builds the `kind-timeout-cancels-provider-future` provider conformance check.
pub fn Fn(Endpoint: &str, Family: &str) -> Conformance_Check {
	Verify("kind-timeout-cancels-provider-future", Endpoint, Family, || {
		Shared_Run(async {
			let Runtime = Runtime::New(
				Configuration::default()
					.With_Timeout(Duration::from_millis(80)),
			);

			let mut Completions = Runtime.Completions();

			let Dropped = Arc::new(AtomicBool::new(false));

			let Invoker:Invoker = {
				let Dropped = Dropped.clone();

				Arc::new(
					move |_invocation:Invocation| -> InvokerFuture {
						let Dropped = Dropped.clone();

						Box::pin(async move {
							let _Guard = DropFlag::Struct(Dropped);

							std::future::pending::<
								Result<Value, ProviderError>,
							>()
							.await
						})
					},
				)
			};

			let Clock = Hosted::Time::System_Clock::New();

			let Began = Clock.Uptime();

			let Settled = Runtime
				.Invoke(
					Kind_Invocation::Fn(
						ProviderType::DTOProviderType::Hover,
						"$provideHover",
					),
					Invoker,
				)
				.await;

			assert_eq!(Settled, Outcome::TimedOut);

			assert!(Clock.Uptime().saturating_sub(Began) < Duration::from_secs(2));

			Eventually::Fn(|| Dropped.load(Ordering::SeqCst)).await;

			Eventually::Fn(|| {
				let Metrics = Runtime.Metrics();

				let Ledger = Runtime.Ledger_Report();

				Metrics.timed_out.Value() == 1
					&& Metrics.operations.timed_out.Value() == 1
					&& Ledger.total == 1
					&& Ledger.failed == 1
			})
			.await;

			let Event = NextEvent::Fn(&mut Completions).await;

			assert_eq!(Event.outcome, Outcome::TimedOut);

			assert_eq!(
				Event.kind,
				Some(ProviderType::DTOProviderType::Hover)
			);

			assert_eq!(Event.protocol, None);

			assert_eq!(Event.method, "$provideHover");

			assert!(Event.key.is_some());

			let Metrics = Runtime.Metrics();

			assert_eq!(Metrics.timed_out.Value(), 1);

			assert_eq!(Metrics.operations.timed_out.Value(), 1);

			assert_eq!(Metrics.delivered.Value(), 0);

			let Report = Runtime.Ledger_Report();

			assert_eq!(Report.total, 1);

			assert_eq!(Report.failed, 1);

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
use serde_json::Value;

use crate::Environment::Language::ReactorProviders::Proactor::{
	Config::Configuration,
	Invocation::{
		Invocation,
		Invoker,
		InvokerFuture,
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
	Invocation::Kind as Kind_Invocation,
};
use crate::IPC::ReactorConformance::Runtime::Run as Shared_Run;
use crate::IPC::ReactorConformance::State::Check::Fn as Verify;
