//! # LibraryMountain::Environment::Language::ReactorProviders::Proactor::Metrics: proactor counters

use Reactor::Operation::MetricsSnapshot;

/// Point-in-time counters of one provider proactor runtime.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Metrics {

	/// Underlying `Reactor::Operation::Operations` counters (submitted,
	/// active, completed, failed, degraded, timed_out, cancelled, rejected,
	/// stale_completions, retries).
	pub operations:MetricsSnapshot,

	/// Settlements with `Outcome::Delivered`.
	pub delivered:u64,

	/// Settlements with `Outcome::Failed`.
	pub failed:u64,

	/// Settlements with `Outcome::Degraded`.
	pub degraded:u64,

	/// Pre-admission or settlement gaps (`Outcome::Gap`).
	pub gaps:u64,

	/// Settlements with `Outcome::TimedOut`.
	pub timed_out:u64,

	/// Settlements with `Outcome::Cancelled`.
	pub cancelled:u64,

	/// Admissions refused because every in-flight permit was taken.
	pub overloaded:u64,

	/// Admissions refused because the completion mailbox was closed.
	pub closed:u64,

	/// Structural gaps delegated to the caller's existing provider path.
	pub fallbacks:u64,
}
