//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Policy: bounded attempt policy
//!
//! ## Contract
//!
//! - `Policy::From_Config` maps `Config::max_attempts` (clamped to at least
//!   one) and `Config::backoff` onto `Reactor::Operation::AttemptPolicy`.
//! - `should_retry` accepts only prepare-stage failures that report themselves
//!   retryable; commit failures are never retried.
//! - `is_best_effort` is always false: an exhausted attempt bound settles as
//!   `Failed`, never `Degraded`.
//!
//! ## Limits
//!
//! - The default `max_attempts` is one, so the policy performs no retry unless
//!   an operator explicitly opts in through `Config::With_Attempts`. Gallery
//!   transport failures are already retried (bounded, 3 attempts) inside
//!   `Gallery::Transport::Send_With_Retry`; an outer retry re-runs the whole
//!   prepare, including metadata resolution.

use std::time::Duration;

use Reactor::Operation::AttemptPolicy;

use super::{
	Config::Config,
	Outcome::{Failure, Stage},
};

/// Attempt policy adapting `Config` to `Reactor::Operation::AttemptPolicy`.
#[derive(Clone, Debug)]
pub(crate) struct Policy {

	/// Total attempt bound.
	max_attempts:u32,

	/// Fixed backoff between retryable prepare attempts.
	backoff:Duration,
}

impl Policy {

	/// Build the policy from proactor configuration.
	pub(crate) fn From_Config(config:&Config) -> Self {
		Self { max_attempts:config.max_attempts.max(1), backoff:config.backoff }
	}
}

impl AttemptPolicy<Failure> for Policy {

	fn max_attempts(&self) -> u32 { self.max_attempts }

	fn backoff(&self) -> Duration { self.backoff }

	fn should_retry(&self, failure:&Failure) -> bool {
		failure.stage == Stage::Preparing && failure.Is_Retryable()
	}

	fn is_best_effort(&self) -> bool { false }
}
