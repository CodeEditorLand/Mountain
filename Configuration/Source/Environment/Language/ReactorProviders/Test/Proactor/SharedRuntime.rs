//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Proactor::SharedRuntime: shared_runtime_is_process_wide

/// The process-wide runtime is a single shared instance on the shared Tokio
/// runtime and delivers through its proactor.
#[test]
fn Fn() {

	let first = Runtime::Shared();

	assert!(std::ptr::eq(first, Runtime::Shared()));

	Shared::Get().block_on(async {
		let delivered_before = first.Metrics().delivered.Value();

		assert_eq!(
			first
				.Invoke(
					KindInvocation::Fn(ProviderType::DTOProviderType::Hover, "$provideHover"),

					ImmediateInvoker::Fn(json!({ "shared":true })),
				)
				.await,

			Outcome::Delivered(json!({ "shared":true }))
		);

		Eventually::Fn(|| first.Metrics().delivered.Value() > delivered_before).await;

		assert!(first.Metrics().delivered.Value() > delivered_before);
	});
}

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::json;

use crate::Environment::Language::ReactorProviders::Proactor::{
	Outcome::Outcome,
	Runtime::Runtime,
	Shared,
};
use crate::Environment::Language::ReactorProviders::Test::Support::{
	Eventually,
	ImmediateInvoker,
	KindInvocation,
};
