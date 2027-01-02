//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Proactor::RetryDegradeMetrics: retries_degrade_and_metrics_are_accounted

/// Retryable transient failures retry up to the bound and settle `Degraded`
/// for a best-effort policy, with retry/degrade counters and ledger entries.
#[test]
fn Fn() {

	Shared::Get().block_on(async {
		let runtime = Runtime::New(Configuration::default().With_Attempts(
			2,

			Duration::from_millis(1),

			true,
		));

		let attempts = Arc::new(AtomicUsize::new(0));

		let transient:Invoker = {
			let attempts = attempts.clone();

			Arc::new(move |_invocation:Invocation| -> InvokerFuture {
				let attempts = attempts.clone();

				Box::pin(async move {
					attempts.fetch_add(1, Ordering::SeqCst);

					Err(ProviderError::Transient {
						description:"try again".to_string(),
					})
				})
			})
		};

		assert_eq!(
			runtime
				.Invoke(
					KindInvocation::Fn(ProviderType::DTOProviderType::Hover, "$provideHover"),

					transient,
				)
				.await,

			Outcome::Degraded(ProviderError::Transient {
				description:"try again".to_string(),
			})
		);

		assert_eq!(attempts.load(Ordering::SeqCst), 2);

		Eventually::Fn(|| runtime.Metrics().degraded.Value() == 1).await;

		let metrics = runtime.Metrics();

		assert_eq!(metrics.degraded.Value(), 1);

		assert_eq!(metrics.operations.degraded.Value(), 1);

		assert_eq!(metrics.operations.retries.Value(), 1);

		assert_eq!(metrics.operations.submitted.Value(), 1);

		let report = runtime.Ledger_Report();

		assert_eq!(report.degraded, 1);

		assert_eq!(report.total, 1);

		let strict = Runtime::New(Configuration::default().With_Attempts(
			2,

			Duration::ZERO,

			false,
		));

		let failing:Invoker =
			Arc::new(|_invocation:Invocation| -> InvokerFuture {
				Box::pin(async move {
					Err(ProviderError::Transient {
						description:"still failing".to_string(),
					})
				})
			});

		assert_eq!(
			strict
				.Invoke(
					KindInvocation::Fn(ProviderType::DTOProviderType::Hover, "$provideHover"),

					failing,
				)
				.await,

			Outcome::Failed(ProviderError::Transient {
				description:"still failing".to_string(),
			})
		);

		Eventually::Fn(|| strict.Metrics().failed.Value() == 1).await;

		assert_eq!(strict.Metrics().operations.retries.Value(), 1);
	});
}

use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
use std::time::Duration;

use Common::LanguageFeature::DTO::ProviderType;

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
	Shared,
};
use crate::Environment::Language::ReactorProviders::Test::Support::{
	Eventually,
	KindInvocation,
};
