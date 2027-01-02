//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Proactor::MissingProviderExtHost: missing_provider_and_ext_host_are_structured_or_delegated

/// Missing provider/ext-host is structured under `Unavailable`, delegated to
/// the existing path under `Legacy`, and a failure is never an empty `Ok`.
#[test]
fn Fn() {
	Shared::Get().block_on(async {
		let unavailable = Runtime::New(
			Configuration::default().With_Fallback(Fallback::Unavailable),
		);

		let calls = Arc::new(AtomicUsize::new(0));

		let counting_invoker: Invoker = {
			let calls = calls.clone();

			Arc::new(move |_invocation: Invocation| -> InvokerFuture {
				let calls = calls.clone();

				Box::pin(async move {
					calls.fetch_add(1, Ordering::SeqCst);

					Ok(json!("delegated"))
				})
			})
		};

		let mut missing_sidecar = KindInvocation::Fn(
			ProviderType::DTOProviderType::Hover,
			"$provideHover",
		);

		missing_sidecar.sidecar = String::new();

		let outcome = unavailable
			.Invoke(missing_sidecar.clone(), counting_invoker.clone())
			.await;

		assert_eq!(
			outcome,
			Outcome::Gap(ProviderGap::MissingExtHost {
				kind: "Hover".to_string(),

				method: "$provideHover".to_string(),

				sidecar: String::new(),
			})
		);

		assert_eq!(calls.load(Ordering::SeqCst), 0);

		assert_eq!(unavailable.Metrics().gaps.Value(), 1);

		assert!(outcome.Into_Result().is_err());

		assert!(
			unavailable
				.MissingProvider(ProviderType::DTOProviderType::Hover)
				.is_err()
		);

		assert_eq!(unavailable.Metrics().gaps.Value(), 2);

		assert_eq!(
			unavailable
				.ReportMissingProvider(ProviderType::DTOProviderType::Hover),
			Outcome::Gap(ProviderGap::MissingProvider {
				kind: "Hover".to_string()
			})
		);

		assert!(matches!(
			unavailable.Invoke(KindInvocation::Fn(
			ProviderType::DTOProviderType::InlineEdit,

			"$provideInlineEdit",
		), counting_invoker.clone()).await,

			Outcome::Gap(ProviderGap::Unsupported { ref kind, .. })
				if kind.as_str() == "InlineEdit"
		));

		assert_eq!(calls.load(Ordering::SeqCst), 0);

		assert_eq!(
			unavailable
				.Invoke(
					KindInvocation::Fn(
						ProviderType::DTOProviderType::Hover,
						"$provideNotHover"
					),
					counting_invoker.clone()
				)
				.await,
			Outcome::Gap(ProviderGap::UnknownInvocation {
				kind: "Hover".to_string(),

				method: "$provideNotHover".to_string(),
			})
		);

		assert_eq!(calls.load(Ordering::SeqCst), 0);

		let failing: Invoker =
			Arc::new(|_invocation: Invocation| -> InvokerFuture {
				Box::pin(async move {
					Err(ProviderError::Forward {
						description: "ext host unreachable".to_string(),
					})
				})
			});

		let outcome = unavailable
			.Invoke(
				KindInvocation::Fn(
					ProviderType::DTOProviderType::Hover,
					"$provideHover",
				),
				failing,
			)
			.await;

		assert_eq!(
			outcome,
			Outcome::Failed(ProviderError::Forward {
				description: "ext host unreachable".to_string(),
			})
		);

		assert!(outcome.Into_Result().is_err());

		// A real JSON null reply is Delivered, not a gap.
		let null_outcome = Outcome::Delivered(Value::Null);

		assert!(null_outcome.Is_Delivered());

		assert!(matches!(null_outcome.Into_Result(), Ok(Value::Null)));

		assert!(Outcome::TimedOut.Into_Result().is_err());

		assert!(Outcome::Cancelled.Into_Result().is_err());

		let legacy = Runtime::New(
			Configuration::default().With_Fallback(Fallback::Legacy),
		);

		assert_eq!(
			legacy.Invoke(missing_sidecar, counting_invoker).await,
			Outcome::Delivered(json!("delegated"))
		);

		assert_eq!(calls.load(Ordering::SeqCst), 1);

		assert_eq!(legacy.Metrics().fallbacks.Value(), 1);

		assert_eq!(legacy.Metrics().gaps.Value(), 1);

		assert!(
			legacy
				.MissingProvider(ProviderType::DTOProviderType::Hover)
				.is_ok()
		);

		assert_eq!(legacy.Metrics().gaps.Value(), 2);

		assert_eq!(
			legacy.ReportMissingProvider(ProviderType::DTOProviderType::Hover),
			Outcome::Gap(ProviderGap::MissingProvider {
				kind: "Hover".to_string()
			})
		);
	});
}

use std::sync::{
	Arc,
	atomic::{AtomicUsize, Ordering},
};

use Common::LanguageFeature::DTO::ProviderType;
use Reactor::Capability::Fallback::Fallback;
use serde_json::{Value, json};

use crate::Environment::Language::ReactorProviders::{
	Proactor::{
		Config::Configuration,
		Invocation::{Invocation, Invoker, InvokerFuture},
		Outcome::{Outcome, ProviderError, ProviderGap},
		Runtime::Runtime,
		Shared,
	},
	Test::Support::KindInvocation,
};