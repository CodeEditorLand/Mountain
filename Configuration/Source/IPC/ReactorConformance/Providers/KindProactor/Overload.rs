//! # LibraryMountain::IPC::ReactorConformance::Providers::KindProactor::Overload: provider-kind overload and recovery checks
//!
//! ## Contract
//!
//! - `Fn(Endpoint, Family)` builds the `"kind-overload-rejects-and-recovers"`
//!   check: a runtime with `With_Max_In_Flight(1)` and a five-second timeout
//!   admits and starts the first submission; a second `Invoke` is rejected with
//!   `Outcome::Gap(ProviderGap::Overloaded { max_in_flight: 1 })` without
//!   running the invoker again.
//! - Metrics report overloaded 1, gaps 1, operations rejected 1, fallbacks 0,
//!   `In_Flight() == 1` and `Max_In_Flight() == 1`; releasing the gate delivers
//!   the first operation, eventually completing one operation (delivered 1,
//!   operations completed 1, active 0, ledger total 2, delivered 1, gaps 1),
//!   and cancelling the settled key returns false.
//!
//! ## Limits
//!
//! - Uses a fake semaphore-gated invoker only; no sidecar or extension host.

/// Builds the `kind-overload-rejects-and-recovers` provider conformance check.
pub fn Fn(Endpoint: &str, Family: &str) -> Conformance_Check {
	Verify("kind-overload-rejects-and-recovers", Endpoint, Family, || {
		Shared_Run(async {
			let Runtime = Runtime::New(
				Configuration::default()
					.With_Max_In_Flight(1)
					.With_Timeout(Duration::from_secs(5)),
			);

			let Gate = Arc::new(Semaphore::new(0));

			let Started = Arc::new(Semaphore::new(0));

			let Calls = Arc::new(AtomicUsize::new(0));

			let Invoker:Invoker = {
				let Gate = Gate.clone();

				let Started = Started.clone();

				let Calls = Calls.clone();

				Arc::new(
					move |_invocation:Invocation| -> InvokerFuture {
						let Gate = Gate.clone();

						let Started = Started.clone();

						let Calls = Calls.clone();

						Box::pin(async move {
							Calls.fetch_add(1, Ordering::SeqCst);

							Started.add_permits(1);

							Gate.acquire()
								.await
								.expect("gate permit")
								.forget();

							Ok(json!({ "ok":true }))
						})
					},
				)
			};

			let Request = Kind_Invocation::Fn(
				ProviderType::DTOProviderType::Hover,
				"$provideHover",
			);

			let First = Runtime
				.Submit(Request.clone(), Invoker.clone())
				.expect("first admitted");

			let First_Key = First.Key();

			Started
				.acquire()
				.await
				.expect("first started")
				.forget();

			let Rejected =
				Runtime.Invoke(Request, Invoker).await;

			assert_eq!(
				Rejected,
				Outcome::Gap(ProviderGap::Overloaded {
					max_in_flight:1,
				})
			);

			assert_eq!(Calls.load(Ordering::SeqCst), 1);

			let Metrics = Runtime.Metrics();

			assert_eq!(Metrics.overloaded.Value(), 1);

			assert_eq!(Metrics.gaps.Value(), 1);

			assert_eq!(Metrics.operations.rejected.Value(), 1);

			assert_eq!(Metrics.fallbacks.Value(), 0);

			assert_eq!(Runtime.In_Flight(), 1);

			assert_eq!(Runtime.Max_In_Flight(), 1);

			Gate.add_permits(1);

			assert_eq!(
				First.Wait().await,
				Outcome::Delivered(json!({ "ok":true }))
			);

			Eventually::Fn(|| {
				let Metrics = Runtime.Metrics();

				let Ledger = Runtime.Ledger_Report();

				Metrics.delivered.Value() == 1
					&& Metrics.operations.completed.Value() == 1
					&& Metrics.operations.active.Value() == 0
					&& Ledger.total == 2
					&& Ledger.delivered == 1
			})
			.await;

			assert!(!Runtime.Cancel(First_Key).await);

			let Metrics = Runtime.Metrics();

			assert_eq!(Metrics.delivered.Value(), 1);

			assert_eq!(Metrics.fallbacks.Value(), 0);

			assert_eq!(Metrics.operations.completed.Value(), 1);

			assert_eq!(Runtime.In_Flight(), 0);

			let Report = Runtime.Ledger_Report();

			assert_eq!(Report.total, 2);

			assert_eq!(Report.delivered, 1);

			assert_eq!(Report.gaps, 1);
		});
	})
}

use std::sync::{
	Arc,
	atomic::{AtomicUsize, Ordering},
};
use std::time::Duration;

use Common::LanguageFeature::DTO::ProviderType;
use Reactor::Conformance::Check as Conformance_Check;
use serde_json::json;
use tokio::sync::Semaphore;

use crate::Environment::Language::ReactorProviders::Proactor::{
	Config::Configuration,
	Invocation::{
		Invocation,
		Invoker,
		InvokerFuture,
	},
	Outcome::{
		Outcome,
		ProviderGap,
	},
	Runtime::Runtime,
};
use crate::IPC::ReactorConformance::Providers::Support::{
	Eventually,
	Invocation::Kind as Kind_Invocation,
};
use crate::IPC::ReactorConformance::Runtime::Run as Shared_Run;
use crate::IPC::ReactorConformance::State::Check::Fn as Verify;
