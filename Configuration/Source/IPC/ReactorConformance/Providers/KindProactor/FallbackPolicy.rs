//! # LibraryMountain::IPC::ReactorConformance::Providers::KindProactor::FallbackPolicy: provider-kind fallback policy and delegation checks
//!
//! ## Contract
//!
//! - `Fn(Endpoint, Family)` builds the
//!   `"kind-fallback-policy-and-delegation"` check: under
//!   `Fallback::Unavailable`, a missing sidecar returns a structured
//!   `MissingExtHost` gap and never runs the invoker (gaps 1, fallbacks 0,
//!   `Into_Result()` is `Err`).
//! - `Fallback::Legacy` delegates to the invoker and delivers
//!   `"delegated"` (calls 1, fallbacks 1, gaps 1), `MissingProvider` returns
//!   `Ok`, `ReportMissingProvider` returns a `MissingProvider` gap (gaps 2 and
//!   3, fallbacks 1), and a failing delegated invocation surfaces `Failed`
//!   (never an empty `Ok`) with fallbacks 2 and gaps 4; `Fallback::Degraded`
//!   also delegates and delivers (calls 2, fallbacks 1, gaps 1).
//!
//! ## Limits
//!
//! - Delegation targets the caller-supplied fake invoker only.

/// Builds the `kind-fallback-policy-and-delegation` provider conformance check.
pub fn Fn(Endpoint: &str, Family: &str) -> Conformance_Check {
	Verify("kind-fallback-policy-and-delegation", Endpoint, Family, || {
		Shared_Run(async {
			let Calls = Arc::new(AtomicUsize::new(0));

			let Counting:Invoker = {
				let Calls = Calls.clone();

				Arc::new(
					move |_invocation:Invocation| -> InvokerFuture {
						let Calls = Calls.clone();

						Box::pin(async move {
							Calls.fetch_add(1, Ordering::SeqCst);

							Ok(json!("delegated"))
						})
					},
				)
			};

			let Missing = || {
				let mut Request = Kind_Invocation::Fn(
					ProviderType::DTOProviderType::Hover,
					"$provideHover",
				);

				Request.sidecar = String::new();

				Request
			};

			let Unavailable = Runtime::New(
				Configuration::default()
					.With_Fallback(Fallback::Unavailable),
			);

			let Settled = Unavailable
				.Invoke(Missing(), Counting.clone())
				.await;

			assert_eq!(
				Settled,
				Outcome::Gap(ProviderGap::MissingExtHost {
					kind:"Hover".to_string(),

					method:"$provideHover".to_string(),

					sidecar:String::new(),
				})
			);

			assert_eq!(Calls.load(Ordering::SeqCst), 0);

			assert_eq!(Unavailable.Metrics().gaps.Value(), 1);

			assert_eq!(Unavailable.Metrics().fallbacks.Value(), 0);

			assert!(Settled.Into_Result().is_err());

			let Legacy = Runtime::New(
				Configuration::default()
					.With_Fallback(Fallback::Legacy),
			);

			let Settled = Legacy
				.Invoke(Missing(), Counting.clone())
				.await;

			assert_eq!(
				Settled,
				Outcome::Delivered(json!("delegated"))
			);

			assert_eq!(Calls.load(Ordering::SeqCst), 1);

			assert_eq!(Legacy.Metrics().fallbacks.Value(), 1);

			assert_eq!(Legacy.Metrics().gaps.Value(), 1);

			assert!(
				Legacy
					.MissingProvider(ProviderType::DTOProviderType::Hover)
					.is_ok()
			);

			assert_eq!(Legacy.Metrics().gaps.Value(), 2);

			assert_eq!(Legacy.Metrics().fallbacks.Value(), 1);

			assert_eq!(
				Legacy.ReportMissingProvider(
					ProviderType::DTOProviderType::Hover
				),
				Outcome::Gap(ProviderGap::MissingProvider {
					kind:"Hover".to_string(),
				})
			);

			assert_eq!(Legacy.Metrics().gaps.Value(), 3);

			// Degraded fallback policy delegates too.
			let Degraded = Runtime::New(
				Configuration::default()
					.With_Fallback(Fallback::Degraded),
			);

			let Settled = Degraded
				.Invoke(Missing(), Counting.clone())
				.await;

			assert_eq!(
				Settled,
				Outcome::Delivered(json!("delegated"))
			);

			assert_eq!(Calls.load(Ordering::SeqCst), 2);

			assert_eq!(Degraded.Metrics().fallbacks.Value(), 1);

			assert_eq!(Degraded.Metrics().gaps.Value(), 1);

			// A failing delegated invocation surfaces `Failed`,
			// never an empty `Ok`.
			let Failing:Invoker = Arc::new(
				|_invocation:Invocation| -> InvokerFuture {
					Box::pin(async move {
						Err(ProviderError::Forward {
							description:"legacy failed"
								.to_string(),
						})
					})
				},
			);

			let Settled =
				Legacy.Invoke(Missing(), Failing).await;

			assert_eq!(
				Settled,
				Outcome::Failed(ProviderError::Forward {
					description:"legacy failed".to_string(),
				})
			);

			assert!(Settled.Into_Result().is_err());

			assert_eq!(Legacy.Metrics().fallbacks.Value(), 2);

			assert_eq!(Legacy.Metrics().gaps.Value(), 4);
		});
	})
}

use std::sync::{
	Arc,
	atomic::{AtomicUsize, Ordering},
};

use Common::LanguageFeature::DTO::ProviderType;
use Reactor::Capability::Fallback;
use Reactor::Conformance::Check as Conformance_Check;
use serde_json::json;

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
		ProviderGap,
	},
	Runtime::Runtime,
};
use crate::IPC::ReactorConformance::Providers::Support::Invocation::Kind as Kind_Invocation;
use crate::IPC::ReactorConformance::Runtime::Run as Shared_Run;
use crate::IPC::ReactorConformance::State::Check::Fn as Verify;
