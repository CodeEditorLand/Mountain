//! # LibraryMountain::IPC::ReactorConformance::Providers::SharedRuntime::Delivery: process-wide shared runtime delivery check
//!
//! ## Contract
//!
//! - `Fn(Endpoint, Family)` builds the
//!   `"shared-runtime-delivers-monotonically"` check: `Runtime::Shared()`
//!   returns the same process-wide singleton pointer on both calls; a hover
//!   invocation through the shared runtime with an immediate invoker delivers
//!   its shared JSON payload, the delivered counter eventually rises by at
//!   least one from the pre-invocation snapshot and is at least 1, and
//!   `Max_In_Flight()` is 16.
//!
//! ## Limits
//!
//! - The shared process-wide runtime is checked with monotonic counter bounds
//!   because other suites may run concurrently in the same process; fake
//!   invoker only.

/// Builds the `shared-runtime-delivers-monotonically` provider conformance check.
pub fn Fn(Endpoint: &str, Family: &str) -> Conformance_Check {
	Verify("shared-runtime-delivers-monotonically", Endpoint, Family, || {
		let First = Runtime::Shared();

		let Second = Runtime::Shared();

		assert!(std::ptr::eq(First, Second));

		Shared_Run(async {
			let Before = First.Metrics().delivered.Value();

			let Settled = First
				.Invoke(
					Kind_Invocation::Fn(
						ProviderType::DTOProviderType::Hover,
						"$provideHover",
					),
					Immediate_Invoker::Fn(json!({ "shared":true })),
				)
				.await;

			assert_eq!(
				Settled,
				Outcome::Delivered(json!({ "shared":true }))
			);

			Eventually::Fn(|| {
				First.Metrics().delivered.Value() >= Before + 1
			})
			.await;

			assert!(First.Metrics().delivered.Value() >= 1);

			assert_eq!(First.Max_In_Flight(), 16);
		});
	})
}

use Common::LanguageFeature::DTO::ProviderType;
use Reactor::Conformance::Check as Conformance_Check;
use serde_json::json;

use crate::Environment::Language::ReactorProviders::Proactor::{
	Outcome::Outcome,
	Runtime::Runtime,
};
use crate::IPC::ReactorConformance::Providers::Support::{
	Eventually,
	Invocation::{
		Immediate as Immediate_Invoker,
		Kind as Kind_Invocation,
	},
};
use crate::IPC::ReactorConformance::Runtime::Run as Shared_Run;
use crate::IPC::ReactorConformance::State::Check::Fn as Verify;
