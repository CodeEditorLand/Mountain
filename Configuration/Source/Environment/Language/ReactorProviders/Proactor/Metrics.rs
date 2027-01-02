//! # LibraryMountain::Environment::Language::ReactorProviders::Proactor::Metrics: proactor counters

/// Point-in-time counters of one provider proactor runtime.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Metrics {
	/// Underlying `Reactor::Operation::Operations` counters (submitted,
	/// active, completed, failed, degraded, timed_out, cancelled, rejected,
	/// stale_completions, retries).
	pub operations: MetricsSnapshot,

	/// Settlements with `Outcome::Delivered`.
	pub delivered: Common::Notice::ContainerCount,

	/// Settlements with `Outcome::Failed`.
	pub failed: Common::Notice::ContainerCount,

	/// Settlements with `Outcome::Degraded`.
	pub degraded: Common::Notice::ContainerCount,

	/// Pre-admission or settlement gaps (`Outcome::Gap`).
	pub gaps: Common::Notice::ContainerCount,

	/// Settlements with `Outcome::TimedOut`.
	pub timed_out: Common::Notice::ContainerCount,

	/// Settlements with `Outcome::Cancelled`.
	pub cancelled: Common::Notice::ContainerCount,

	/// Admissions refused because every in-flight permit was taken.
	pub overloaded: Common::Notice::ContainerCount,

	/// Admissions refused because the completion mailbox was closed.
	pub closed: Common::Notice::ContainerCount,

	/// Structural gaps delegated to the caller's existing provider path.
	pub fallbacks: Common::Notice::ContainerCount,
}

use Reactor::Operation::MetricsSnapshot::MetricsSnapshot;
