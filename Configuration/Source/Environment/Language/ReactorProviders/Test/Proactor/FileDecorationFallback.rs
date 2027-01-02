//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Proactor::FileDecorationFallback: file_decoration_is_admitted_under_unavailable_and_legacy

/// `FileDecoration` is admitted for `$provideFileDecoration` under both
/// `Fallback::Unavailable` and the default `Legacy` policy instead of being
/// rejected as `ProviderGap::Unsupported`; the invoker runs and delivers, and
/// a missing provider under `Unavailable` is reported as `MissingProvider`.
#[test]
fn Fn() {

	Shared::Get().block_on(async {
		for policy in [Fallback::Unavailable, Fallback::Legacy] {
			let runtime = Runtime::New(Configuration::default().With_Fallback(policy));

			let calls = Arc::new(AtomicUsize::new(0));

			let invoker:Invoker = {
				let calls = calls.clone();

				Arc::new(move |_invocation:Invocation| -> InvokerFuture {
					let calls = calls.clone();

					Box::pin(async move {
						calls.fetch_add(1, Ordering::SeqCst);

						Ok(json!({ "badge":"!", "propagate":true }))
					})
				})
			};

			let invocation = KindInvocation::Fn(
				ProviderType::DTOProviderType::FileDecoration,

				"$provideFileDecoration",
			);

			assert_eq!(
				runtime
					.Submit(invocation.clone(), invoker.clone())
					.expect("file decoration invocation admitted")
					.Wait()
					.await,

				Outcome::Delivered(json!({ "badge":"!", "propagate":true }))
			);

			assert_eq!(calls.load(Ordering::SeqCst), 1);

			assert_eq!(runtime.Metrics().gaps.Value(), 0);

			assert_eq!(
				runtime.Invoke(invocation, invoker).await,

				Outcome::Delivered(json!({ "badge":"!", "propagate":true }))
			);

			assert_eq!(calls.load(Ordering::SeqCst), 2);
		}

		let unavailable = Runtime::New(
			Configuration::default().With_Fallback(Fallback::Unavailable),
		);

		assert_eq!(
			unavailable
				.ReportMissingProvider(ProviderType::DTOProviderType::FileDecoration),

			Outcome::Gap(ProviderGap::MissingProvider {
				kind:"FileDecoration".to_string()
			})
		);

		assert!(
			unavailable
				.MissingProvider(ProviderType::DTOProviderType::FileDecoration)
				.is_err()
		);
	});
}

use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

use Common::LanguageFeature::DTO::ProviderType;
use Reactor::Capability::Fallback;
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
		ProviderGap,
	},
	Runtime::Runtime,
	Shared,
};
use crate::Environment::Language::ReactorProviders::Test::Support::KindInvocation;
