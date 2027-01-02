//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Test::Config_Clamps_Bounds: config defaults and clamping are predictable
//!
//! ## Contract
//!
//! - `Configuration::default()` MUST be 256 per-sidecar jobs, 64 gap entries, a
//!   2-attempt policy and a fixed 25 ms backoff.
//! - `Configuration::new` MUST clamp zero capacities to one, oversize
//!   capacities to their maxima, and delegate attempt clamping to
//!   `RetryPolicy`.
//!
//! ## Limits
//!
//! - `Configuration::from_env` is not exercised because it reads process-global
//!   environment state that parallel tests could observe.

use std::time::Duration;

use ::Hosted::Execution::BestEffort::RetryPolicy::RetryPolicy;

use super::super::Configuration;

#[test]
fn Config_Defaults_And_Clamps_Capacities() {
	let default = Configuration::default();

	assert_eq!(default.per_sidecar_capacity, 256);

	assert_eq!(default.gap_capacity, 64);

	assert_eq!(default.policy.max_attempts(), 2);

	assert_eq!(default.policy.backoff(), Duration::from_millis(25));

	let zero = Configuration::new(0, 0, RetryPolicy::new(0));

	assert_eq!(zero.per_sidecar_capacity, 1);

	assert_eq!(zero.gap_capacity, 1);

	assert_eq!(zero.policy.max_attempts(), 1);

	let huge =
		Configuration::new(usize::MAX, usize::MAX, RetryPolicy::new(999));

	assert_eq!(huge.per_sidecar_capacity, 4096);

	assert_eq!(huge.gap_capacity, 1024);

	assert_eq!(huge.policy.max_attempts(), 16);

	let normal = Configuration::new(12, 7, RetryPolicy::new(3));

	assert_eq!(normal.per_sidecar_capacity, 12);

	assert_eq!(normal.gap_capacity, 7);

	assert_eq!(normal.policy.max_attempts(), 3);
}
