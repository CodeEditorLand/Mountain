//! # LibraryMountain::Environment::Language::ReactorProviders::Proactor::Policy: bounded attempt policy

/// Attempt policy adapting `Configuration` to
/// `Reactor::Operation::AttemptPolicy`.
#[derive(Clone, Debug)]
pub(crate) struct Policy {
	/// Total attempt bound.
	max_attempts: u32,

	/// Fixed backoff between attempts.
	backoff: Duration,

	/// Whether exhausted retries settle as `Degraded`.
	best_effort: bool,
}

impl Policy {
	/// Build the policy from proactor configuration.
	pub(crate) fn From_Config(config: &Configuration) -> Self {
		Self {
			max_attempts: config.max_attempts.max(1),

			backoff: config.backoff,

			best_effort: config.best_effort,
		}
	}
}

impl AttemptPolicy<ProviderError> for Policy {
	fn max_attempts(&self) -> u32 { self.max_attempts }

	fn backoff(&self) -> Duration { self.backoff }

	fn should_retry(&self, error: &ProviderError) -> bool {
		error.Is_Retryable()
	}

	fn is_best_effort(&self) -> bool { self.best_effort }
}

impl AttemptPolicy<ProviderFailure> for Policy {
	fn max_attempts(&self) -> u32 { self.max_attempts }

	fn backoff(&self) -> Duration { self.backoff }

	fn should_retry(&self, failure: &ProviderFailure) -> bool {
		failure.error.Is_Retryable()
	}

	fn is_best_effort(&self) -> bool { self.best_effort }
}

use std::time::Duration;

use Reactor::Operation::AttemptPolicy::AttemptPolicy;

use super::{
	Config::Configuration,
	Outcome::ProviderError,
	State::ProviderFailure,
};
