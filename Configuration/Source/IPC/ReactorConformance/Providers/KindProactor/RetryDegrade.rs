//! # LibraryMountain::IPC::ReactorConformance::Providers::KindProactor::RetryDegrade: provider-kind retry, degrade and failure checks
//!
//! ## Contract
//!
//! - `Fn(Endpoint, Family)` builds the `"kind-retry-degrade-and-failure"`
//!   check: a best-effort runtime with `With_Attempts(2, 1 ms, true)` retries a
//!   transient error twice and settles `Outcome::Degraded` carrying the last
//!   transient error; attempts equal 2 and metrics report degraded 1,
//!   operations degraded 1, operations retries 1, operations submitted 1,
//!   ledger total 1 and degraded 1.
//! - Strict mode (`With_Attempts(2, Duration::ZERO, false)`) settles
//!   `Outcome::Failed` after the attempt bound (failed 1, operations retries 1,
//!   degraded 0); a non-retryable `ProviderError::Forward` under three attempts
//!   is attempted once and settles `Failed` with operations retries 0.
//!
//! ## Limits
//!
//! - Uses fake invokers only; the retry backoff is a fixed short or zero
//!   duration and the wall clock is not asserted.

/// Builds the `kind-retry-degrade-and-failure` provider conformance check.
pub fn Fn(Endpoint: &str, Family: &str) -> Conformance_Check {
	Verify("kind-retry-degrade-and-failure", Endpoint, Family, || {
		Shared_Run(async {
			let Runtime =
				Runtime::New(Configuration::default().With_Attempts(
					2,
					Duration::from_millis(1),
					true,
				));

			let Attempts = Arc::new(AtomicUsize::new(0));

			let Transient:Invoker = {
				let Attempts = Attempts.clone();

				Arc::new(
					move |_invocation:Invocation| -> InvokerFuture {
						let Attempts = Attempts.clone();

						Box::pin(async move {
							Attempts.fetch_add(1, Ordering::SeqCst);

							Err(ProviderError::Transient {
								description:"try again".to_string(),
							})
						})
					},
				)
			};

			let Settled = Runtime
				.Invoke(
					Kind_Invocation::Fn(
						ProviderType::DTOProviderType::Hover,
						"$provideHover",
					),
					Transient,
				)
				.await;

			assert_eq!(
				Settled,
				Outcome::Degraded(ProviderError::Transient {
					description:"try again".to_string(),
				})
			);

			assert_eq!(Attempts.load(Ordering::SeqCst), 2);

			Eventually::Fn(|| {
				let Metrics = Runtime.Metrics();

				let Ledger = Runtime.Ledger_Report();

				Metrics.degraded.Value() == 1
					&& Metrics.operations.degraded.Value() == 1
					&& Metrics.operations.retries.Value() == 1
					&& Ledger.total == 1
					&& Ledger.degraded == 1
			})
			.await;

			let Metrics = Runtime.Metrics();

			assert_eq!(Metrics.degraded.Value(), 1);

			assert_eq!(Metrics.failed.Value(), 0);

			assert_eq!(Metrics.operations.submitted.Value(), 1);

			assert_eq!(Metrics.operations.retries.Value(), 1);

			let Report = Runtime.Ledger_Report();

			assert_eq!(Report.degraded, 1);

			assert_eq!(Report.total, 1);

			assert_eq!(Report.delivered, 0);

			assert_eq!(Report.gaps, 0);

			// Strict mode (not best-effort) settles `Failed`
			// after the same retry bound.
			let Strict =
				Runtime::New(Configuration::default().With_Attempts(
					2,
					Duration::ZERO,
					false,
				));

			let Failing:Invoker = Arc::new(
				|_invocation:Invocation| -> InvokerFuture {
					Box::pin(async move {
						Err(ProviderError::Transient {
							description:"still failing"
								.to_string(),
						})
					})
				},
			);

			let Settled = Strict
				.Invoke(
					Kind_Invocation::Fn(
						ProviderType::DTOProviderType::Hover,
						"$provideHover",
					),
					Failing,
				)
				.await;

			assert_eq!(
				Settled,
				Outcome::Failed(ProviderError::Transient {
					description:"still failing".to_string(),
				})
			);

			Eventually::Fn(|| Strict.Metrics().failed.Value() == 1).await;

			assert_eq!(Strict.Metrics().operations.retries.Value(), 1);

			assert_eq!(Strict.Metrics().degraded.Value(), 0);

			// A non-retryable forward failure is attempted once
			// even under a multi-attempt policy.
			let Forward_Runtime =
				Runtime::New(Configuration::default().With_Attempts(
					3,
					Duration::ZERO,
					false,
				));

			let Forward_Attempts =
				Arc::new(AtomicUsize::new(0));

			let Forward:Invoker = {
				let Forward_Attempts = Forward_Attempts.clone();

				Arc::new(
					move |_invocation:Invocation| -> InvokerFuture {
						let Forward_Attempts = Forward_Attempts.clone();

						Box::pin(async move {
							Forward_Attempts
								.fetch_add(1, Ordering::SeqCst);

							Err(ProviderError::Forward {
								description:"ext host unreachable"
									.to_string(),
							})
						})
					},
				)
			};

			let Settled = Forward_Runtime
				.Invoke(
					Kind_Invocation::Fn(
						ProviderType::DTOProviderType::Hover,
						"$provideHover",
					),
					Forward,
				)
				.await;

			assert_eq!(
				Settled,
				Outcome::Failed(ProviderError::Forward {
					description:"ext host unreachable"
						.to_string(),
				})
			);

			assert_eq!(
				Forward_Attempts.load(Ordering::SeqCst),
				1
			);

			Eventually::Fn(|| {
				Forward_Runtime.Metrics().failed.Value() == 1
			})
			.await;

			assert_eq!(
				Forward_Runtime.Metrics().operations.retries.Value(),
				0
			);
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
	Eventually,
	Invocation::Kind as Kind_Invocation,
};
use crate::IPC::ReactorConformance::Runtime::Run as Shared_Run;
use crate::IPC::ReactorConformance::State::Check::Fn as Verify;
