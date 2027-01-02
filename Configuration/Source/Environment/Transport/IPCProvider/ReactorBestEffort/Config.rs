//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Config: bounds and retry policy
//!
//! ## Contract
//!
//! - `per_sidecar_capacity` MUST be clamped to `1..=4096`; `gap_capacity` MUST
//!   be clamped to `1..=1024`; `policy` MUST be a bounded `RetryPolicy`.
//! - `Default` MUST be 256 jobs per sidecar, 64 gap entries, and a policy whose
//!   attempt ceiling is the `Hosted::Backoff::Policy::Policy::Resolve`
//!   `Interactive` class ceiling with the authored
//!   `Rpc.ReactorBestEffort.Backoff` fixed backoff.
//! - `from_env` MUST read `LAND_REACTOR_NOTIFY_CAPACITY` as an optional
//!   positive `usize` override for `per_sidecar_capacity`, clamped by `new`; a
//!   missing or unparseable value falls back to the default.
//!
//! ## Limits
//!
//! - Only the per-sidecar capacity is environment-overridable; the gap ring and
//!   retry policy use their defaults.
//! - Environment variables are read when the proactor is first created, not per
//!   submission.

/// Bounds and retry policy for the best-effort notification proactor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Configuration {
	/// Maximum jobs retained per sidecar lane before the oldest is evicted.
	pub per_sidecar_capacity: usize,

	/// Maximum gap entries retained by the bounded gap ring.
	pub gap_capacity: usize,

	/// Bounded retry policy for transient delivery errors.
	pub policy: RetryPolicy,
}

impl Configuration {
	/// Default jobs retained per sidecar lane.
	pub const DEFAULT_PER_SIDECAR_CAPACITY: usize = 256;

	/// Default gap entries retained by the gap ring.
	pub const DEFAULT_GAP_CAPACITY: usize = 64;

	/// Default fixed backoff between delivery attempts, in milliseconds, from
	/// the authored `Rpc.ReactorBestEffort.Backoff` operation class.
	pub const DEFAULT_BACKOFF_MILLISECONDS: u64 =
		Hosted::Backoff::Policy::Operation_Retry_Milliseconds(
			"Rpc.ReactorBestEffort.Backoff",
		);

	/// Largest accepted per-sidecar capacity.
	pub const MAX_PER_SIDECAR_CAPACITY: usize = 4096;

	/// Largest accepted gap-ring capacity.
	pub const MAX_GAP_CAPACITY: usize = 1024;

	/// Environment variable overriding the per-sidecar capacity.
	pub const ENV_CAPACITY: &'static str = "LAND_REACTOR_NOTIFY_CAPACITY";

	/// Build a config, clamping both capacities into their valid ranges.
	pub const fn new(
		per_sidecar_capacity: usize,

		gap_capacity: usize,

		policy: RetryPolicy,
	) -> Self {
		Self {
			per_sidecar_capacity: clamp(
				per_sidecar_capacity,
				Self::MAX_PER_SIDECAR_CAPACITY,
			),

			gap_capacity: clamp(gap_capacity, Self::MAX_GAP_CAPACITY),

			policy,
		}
	}

	/// Build the default config with the optional environment capacity
	/// override applied.
	pub fn from_env() -> Self {
		let default = Self::default();

		let capacity = Hosted::Environment::Read::String(Self::ENV_CAPACITY)
			.and_then(|value| value.trim().parse::<usize>().ok())
			.unwrap_or(default.per_sidecar_capacity);

		Self::new(capacity, default.gap_capacity, default.policy)
	}
}

impl Default for Configuration {
	fn default() -> Self {
		Self::new(
			Self::DEFAULT_PER_SIDECAR_CAPACITY,
			Self::DEFAULT_GAP_CAPACITY,
			RetryPolicy::with_backoff(
				Hosted::Backoff::Policy::Policy::Resolve(
					Hosted::Backoff::Policy::OperationClass::Interactive,
				)
				.MaxAttempts,
				Duration::from_millis(Self::DEFAULT_BACKOFF_MILLISECONDS),
			),
		)
	}
}

/// Clamp a capacity into `1..=max`.
const fn clamp(capacity: usize, max: usize) -> usize {
	if capacity < 1 {
		1
	} else if capacity > max {
		max
	} else {
		capacity
	}
}

use std::time::Duration;

use ::Hosted::Execution::BestEffort::RetryPolicy::RetryPolicy;
