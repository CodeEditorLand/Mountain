//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Proactor::InFlightOverload: bounded_in_flight_rejects_overload_and_recovers

/// A full in-flight bound rejects a second invocation without starting it and
/// the runtime recovers after settlement.
#[test]
fn Fn() {

	Shared::Get().block_on(async {
		let runtime = Runtime::New(
			Configuration::default()
				.With_Max_In_Flight(1)
				.With_Timeout(Duration::from_secs(5)),
		);

		let gate = Arc::new(Semaphore::new(0));

		let started = Arc::new(Semaphore::new(0));

		let calls = Arc::new(AtomicUsize::new(0));

		let invoker:Invoker = {
			let gate = gate.clone();

			let started = started.clone();

			let calls = calls.clone();

			Arc::new(move |_invocation:Invocation| -> InvokerFuture {
				let gate = gate.clone();

				let started = started.clone();

				let calls = calls.clone();

				Box::pin(async move {
					calls.fetch_add(1, Ordering::SeqCst);

					started.add_permits(1);

					gate.acquire().await.expect("gate permit").forget();

					Ok(json!({ "ok":true }))
				})
			})
		};

		let invocation =
			KindInvocation::Fn(ProviderType::DTOProviderType::Hover, "$provideHover");

		let first = runtime
			.Submit(invocation.clone(), invoker.clone())
			.expect("first admitted");

		let first_key = first.Key();

		started.acquire().await.expect("first started").forget();

		let rejected = runtime.Invoke(invocation, invoker).await;

		assert_eq!(
			rejected,

			Outcome::Gap(ProviderGap::Overloaded { max_in_flight:1 })
		);

		assert_eq!(calls.load(Ordering::SeqCst), 1);

		let metrics = runtime.Metrics();

		assert_eq!(metrics.overloaded.Value(), 1);

		assert_eq!(metrics.gaps.Value(), 1);

		assert_eq!(metrics.operations.rejected.Value(), 1);

		assert_eq!(runtime.In_Flight(), 1);

		gate.add_permits(1);

		assert_eq!(
			first.Wait().await,

			Outcome::Delivered(json!({ "ok":true }))
		);

		Eventually::Fn(|| runtime.Metrics().delivered.Value() == 1).await;

		assert!(!runtime.Cancel(first_key).await);

		let metrics = runtime.Metrics();

		assert_eq!(metrics.delivered.Value(), 1);

		assert_eq!(metrics.fallbacks.Value(), 0);

		assert_eq!(metrics.operations.completed.Value(), 1);

		assert_eq!(runtime.In_Flight(), 0);

		let report = runtime.Ledger_Report();

		assert_eq!(report.total, 2);

		assert_eq!(report.delivered, 1);

		assert_eq!(report.gaps, 1);
	});
}

use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
use std::time::Duration;

use Common::LanguageFeature::DTO::ProviderType;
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
	Shared,
};
use crate::Environment::Language::ReactorProviders::Test::Support::{
	Eventually,
	KindInvocation,
};
