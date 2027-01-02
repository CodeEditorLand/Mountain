//! # LibraryMountain::IPC::ReactorConformance::Providers: provider catalog and proactor checks
//!
//! ## Contract
//!
//! - With `ReactorProviders`, builds one behavioural suite named
//!   `"Providers::CatalogAndProactor"` for family `"Providers"`.
//! - `Providers::Catalog` checks derive the live provider catalog and pin the
//!   fact-derived counts (38 provider kinds, 73 registration wires, 36
//!   non-`ProviderType` protocols, 49 registration APIs with 49 mapped and 0
//!   unmapped, 7 structural gaps), the kind/protocol API mappings and the
//!   routing plan coverage when `Surface_Generated` and `ReactorSchema` are
//!   compiled; without them only the base kind and wire counts are asserted.
//! - `Providers::KindProactor` and `Providers::ProtocolProactor` exercise a
//!   fresh `Proactor::Runtime::Runtime` with fake invokers on the shared
//!   conformance runtime: admission and delivery, structured pre-admission
//!   gaps, overload, timeout, cancellation, retry/degrade policy, fallback
//!   policy, metrics, ledger and completion-event routing.
//! - `Providers::SharedRuntime` checks the process-wide `Runtime::Shared()`
//!   singleton delivers through its proactor with monotonic counters.
//! - Without `ReactorProviders`, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - These are behavioural checks of this crate's provider catalog and proactor
//!   only. They use fake invokers and no sidecar, Vine connection, Tauri
//!   application or live extension host; they do not claim VS Code provider
//!   semantics beyond the catalog mappings and proactor contracts asserted
//!   here.
//! - The shared process-wide runtime is exercised with monotonic counter bounds
//!   because other suites may run concurrently in the same process.
//! - Catalog count checks for protocol, API and gap coverage require both
//!   `Surface_Generated` and `ReactorSchema`; the base kind/wire counts hold
//!   without them.

#[cfg(feature = "ReactorProviders")]
pub mod Catalog;

#[cfg(feature = "ReactorProviders")]
pub mod KindProactor;

#[cfg(feature = "ReactorProviders")]
pub mod ProtocolProactor;

#[cfg(feature = "ReactorProviders")]
pub mod SharedRuntime;

#[cfg(feature = "ReactorProviders")]
pub mod Support;

/// Builds the `Providers` behavioural suite.
pub fn Fn() -> Suite {
	#[cfg(feature = "ReactorProviders")]
	{
		let Family = "Providers";

		let mut Checks = Vec::new();

		Checks.extend(Catalog::Checks(Family));

		Checks.extend(KindProactor::Checks(Family));

		Checks.extend(ProtocolProactor::Checks(Family));

		Checks.extend(SharedRuntime::Checks(Family));

		Suite::new("Providers::CatalogAndProactor", Family, Checks)
	}

	#[cfg(not(feature = "ReactorProviders"))]
	{
		super::State::Unsupported(
			"Providers::CatalogAndProactor",
			"Providers",
			"ReactorProviders",
		)
	}
}

use Reactor::Conformance::Suite::Suite;