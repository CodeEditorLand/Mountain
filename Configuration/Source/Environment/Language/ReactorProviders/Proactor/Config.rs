//! # LibraryMountain::Environment::Language::ReactorProviders::Proactor::Config: proactor bounds and fallback policy

/// Bounds, attempt policy and missing-provider fallback for one proactor
/// runtime.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configuration {
	/// Maximum live provider operations admitted at once (clamped to at least
	/// one by `Operations`).
	pub max_in_flight: usize,

	/// Completion mailbox capacity (clamped to at least one).
	pub capacity: usize,

	/// One total deadline for the whole operation, including retries/backoff.
	pub timeout: Duration,

	/// Maximum attempts for one admitted operation (clamped by the runtime).
	pub max_attempts: u32,

	/// Fixed backoff between retryable attempts.
	pub backoff: Duration,

	/// Whether exhausted retries settle as `Outcome::Degraded`.
	pub best_effort: bool,

	/// Missing-provider / missing-ext-host fallback policy: `Legacy` and
	/// `Degraded` delegate to the caller's existing path, `Unavailable`
	/// returns a structured gap error.
	pub fallback: Fallback,

	/// Maximum distinct surfaces retained by the bounded routing ledger.
	pub ledger_capacity: usize,

	/// Capacity of the completion event broadcast channel.
	pub completion_capacity: usize,
}

impl Default for Configuration {
	fn default() -> Self {
		Self {
			max_in_flight: 16,

			capacity: 64,

			// Backstop above the existing 5 s `ForwardCancellable` timeout so
			// the existing provider path keeps its first-response error shape.
			timeout: Duration::from_millis(6000),

			max_attempts: 1,

			backoff: Duration::ZERO,

			best_effort: false,

			fallback: Fallback::Legacy,

			ledger_capacity: 256,

			completion_capacity: 256,
		}
	}
}

impl Configuration {
	/// Return a copy with a different in-flight bound.
	pub fn With_Max_In_Flight(mut self, max_in_flight: usize) -> Self {
		self.max_in_flight = max_in_flight.max(1);

		self
	}

	/// Return a copy with a different total timeout.
	pub fn With_Timeout(mut self, timeout: Duration) -> Self {
		self.timeout = timeout;

		self
	}

	/// Return a copy with a different missing-provider fallback policy.
	pub fn With_Fallback(mut self, fallback: Fallback) -> Self {
		self.fallback = fallback;

		self
	}

	/// Return a copy with a bounded attempt policy.
	pub fn With_Attempts(
		mut self,

		max_attempts: u32,

		backoff: Duration,

		best_effort: bool,
	) -> Self {
		self.max_attempts = max_attempts;

		self.backoff = backoff;

		self.best_effort = best_effort;

		self
	}
}

use std::time::Duration;

use Reactor::Capability::Fallback::Fallback;
