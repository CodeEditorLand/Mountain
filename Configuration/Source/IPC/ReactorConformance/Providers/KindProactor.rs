//! # LibraryMountain::IPC::ReactorConformance::Providers::KindProactor: provider-kind proactor checks
//!
//! ## Contract
//!
//! - `Checks(Family)` builds the seven `Providers::KindProactor` behavioural
//!   checks in report order: `kind-admission-and-delivery`,
//!   `kind-admission-gaps-are-structured`,
//!   `kind-overload-rejects-and-recovers`,
//!   `kind-timeout-cancels-provider-future`, `kind-cancel-by-key-and-drop`,
//!   `kind-retry-degrade-and-failure` and
//!   `kind-fallback-policy-and-delegation`, on endpoint
//!   `"Providers::KindProactor"` and the supplied family.
//! - Each check exercises a fresh `Proactor::Runtime::Runtime` with fake
//!   invokers on the shared conformance runtime: admission and delivery,
//!   structured pre-admission gaps, overload, timeout, cancellation,
//!   retry/degrade policy, fallback policy, metrics, ledger and
//!   completion-event routing.
//!
//! ## Limits
//!
//! - These are behavioural checks of the provider catalog and proactor only.
//!   They use fake invokers and no sidecar, Vine connection, Tauri application
//!   or live extension host; they do not claim VS Code provider semantics
//!   beyond the catalog mappings and proactor contracts asserted here.
//! - Each check uses a fresh proactor runtime; the shared process-wide
//!   conformance runtime only drives the asynchronous bodies.

pub mod AdmissionAndDelivery;

pub mod AdmissionGap;

pub mod Cancel;

pub mod FallbackPolicy;

pub mod Overload;

pub mod RetryDegrade;

pub mod Timeout;

/// Builds every provider-kind proactor check in report order.
pub fn Checks(Family: &str) -> Vec<Conformance_Check> {
	let Endpoint = "Providers::KindProactor";

	vec![
		AdmissionAndDelivery::Fn(Endpoint, Family),
		AdmissionGap::Fn(Endpoint, Family),
		Overload::Fn(Endpoint, Family),
		Timeout::Fn(Endpoint, Family),
		Cancel::Fn(Endpoint, Family),
		RetryDegrade::Fn(Endpoint, Family),
		FallbackPolicy::Fn(Endpoint, Family),
	]
}

use Reactor::Conformance::Check::Check as Conformance_Check;