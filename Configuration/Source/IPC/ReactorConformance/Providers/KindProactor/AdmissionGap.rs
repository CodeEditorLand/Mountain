//! # LibraryMountain::IPC::ReactorConformance::Providers::KindProactor::AdmissionGap: structured provider-kind admission gaps checks
//!
//! ## Contract
//!
//! - `Fn(Endpoint, Family)` builds the `"kind-admission-gaps-are-structured"`
//!   check: under `Fallback::Unavailable`, an empty method yields
//!   `InvalidRequest`, an empty sidecar yields `MissingExtHost` with kind,
//!   method and sidecar, an unknown method yields `UnknownInvocation`, and
//!   `InlineEdit` yields a structured `Unsupported` gap with its kind label;
//!   the invoker never runs for a rejected request.
//! - `MissingProvider` is `Err` and `ReportMissingProvider` returns a
//!   `MissingProvider` gap; eventually metrics gaps reach 6 and ledger total
//!   and gaps reach 6 with zero delivered, failed, fallbacks, overloaded and
//!   submitted operations; `Into_Result()` never turns a failure, gap,
//!   timeout or cancellation into success, and `as_str` labels
//!   `Delivered`, `TimedOut` and `Cancelled`.
//!
//! ## Limits
//!
//! - Exercises structured pre-admission gaps with a fake counting invoker only.

/// Builds the `kind-admission-gaps-are-structured` provider conformance check.
pub fn Fn(Endpoint: &str, Family: &str) -> Conformance_Check {
	Verify("kind-admission-gaps-are-structured", Endpoint, Family, || {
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

			let Unavailable = Runtime::New(
				Configuration::default()
					.With_Fallback(Fallback::Unavailable),
			);

			let Empty_Method =
				Kind_Invocation::Fn(ProviderType::DTOProviderType::Hover, "");

			assert_eq!(
				Unavailable
					.Invoke(Empty_Method, Counting.clone())
					.await,
				Outcome::Gap(ProviderGap::InvalidRequest {
					reason:"empty invocation method"
						.to_string(),
				})
			);

			let mut Missing_Sidecar = Kind_Invocation::Fn(
				ProviderType::DTOProviderType::Hover,
				"$provideHover",
			);

			Missing_Sidecar.sidecar = String::new();

			assert_eq!(
				Unavailable
					.Invoke(Missing_Sidecar, Counting.clone())
					.await,
				Outcome::Gap(ProviderGap::MissingExtHost {
					kind:"Hover".to_string(),

					method:"$provideHover".to_string(),

					sidecar:String::new(),
				})
			);

			let Unknown_Method = Kind_Invocation::Fn(
				ProviderType::DTOProviderType::Hover,
				"$provideNotHover",
			);

			assert_eq!(
				Unavailable
					.Invoke(Unknown_Method, Counting.clone())
					.await,
				Outcome::Gap(ProviderGap::UnknownInvocation {
					kind:"Hover".to_string(),

					method:"$provideNotHover".to_string(),
				})
			);

			let Unsupported_Kind = Kind_Invocation::Fn(
				ProviderType::DTOProviderType::InlineEdit,
				"$provideInlineEdit",
			);

			let Unsupported_Outcome = Unavailable
				.Invoke(Unsupported_Kind, Counting.clone())
				.await;

			assert!(matches!(
				Unsupported_Outcome,

				Outcome::Gap(ProviderGap::Unsupported {
					ref kind,
					..
				}) if kind == "InlineEdit"
			));

			assert!(Unsupported_Outcome.Into_Result().is_err());

			assert_eq!(
				Calls.load(Ordering::SeqCst),
				0,
				"the invoker must never run for a rejected request"
			);

			assert!(
				Unavailable
					.MissingProvider(ProviderType::DTOProviderType::Hover)
					.is_err()
			);

			assert_eq!(
				Unavailable.ReportMissingProvider(
					ProviderType::DTOProviderType::Hover
				),
				Outcome::Gap(ProviderGap::MissingProvider {
					kind:"Hover".to_string(),
				})
			);

			Eventually::Fn(|| {
				let Metrics = Unavailable.Metrics();

				let Ledger = Unavailable.Ledger_Report();

				Metrics.gaps.Value() == 6
					&& Ledger.total == 6
					&& Ledger.gaps == 6
			})
			.await;

			let Metrics = Unavailable.Metrics();

			assert_eq!(Metrics.delivered.Value(), 0);

			assert_eq!(Metrics.failed.Value(), 0);

			assert_eq!(Metrics.fallbacks.Value(), 0);

			assert_eq!(Metrics.overloaded.Value(), 0);

			assert_eq!(Metrics.operations.submitted.Value(), 0);

			let Ledger = Unavailable.Ledger_Report();

			assert_eq!(Ledger.total, 6);

			assert_eq!(Ledger.gaps, 6);

			assert_eq!(Ledger.delivered, 0);

			assert_eq!(Ledger.failed, 0);

			// `Into_Result` never turns a failure or gap into
			// an empty success.
			assert!(Outcome::TimedOut.Into_Result().is_err());

			assert!(Outcome::Cancelled.Into_Result().is_err());

			assert!(
				Outcome::Failed(ProviderError::Forward {
					description:"downstream".to_string(),
				})
				.Into_Result()
				.is_err()
			);

			assert!(
				Outcome::Degraded(ProviderError::Transient {
					description:"transient".to_string(),
				})
				.Into_Result()
				.is_err()
			);

			assert!(
				Outcome::Gap(ProviderGap::Closed)
					.Into_Result()
					.is_err()
			);

			assert_eq!(
				Outcome::Delivered(json!(null)).as_str(),
				"Delivered"
			);

			assert_eq!(Outcome::TimedOut.as_str(), "TimedOut");

			assert_eq!(
				Outcome::Cancelled.as_str(),
				"Cancelled"
			);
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
use crate::IPC::ReactorConformance::Providers::Support::{
	Eventually,
	Invocation::Kind as Kind_Invocation,
};
use crate::IPC::ReactorConformance::Runtime::Run as Shared_Run;
use crate::IPC::ReactorConformance::State::Check::Fn as Verify;
