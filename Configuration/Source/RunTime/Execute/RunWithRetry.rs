//! # LibraryMountain::RunTime::Execute::RunWithRetry: retrying effect execution
//!
//! ## Contract
//!
//! - `RunWithRetry(Effect, MaximumRetries, InitialDelay) -> Result<TOutput,
//!   TError>`: runs `Effect` through `Trait::Run`, retrying after each failure
//!   up to `MaximumRetries` times and doubling the delay after every failed
//!   attempt.
//! - `MUST` return the first `Ok` immediately.
//! - Refuses an effect that still fails after `MaximumRetries` retries with the
//!   last `TError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not guarantee the trailing `Unknown` error is returned: every loop
//!   exit returns, so that branch is unreachable.
//! - Does not cap the delay growth: `CurrentDelay` doubles without bound.

impl ApplicationRunTime {
	/// Runs `Effect`, retrying up to `MaximumRetries` times with a delay that
	/// starts at `InitialDelay` and doubles after each failed attempt.
	///
	/// # Errors
	///
	/// Returns the effect's last error when every attempt fails.
	///
	/// # Panics
	///
	/// Panics when doubling `InitialDelay` overflows `std::time::Duration`, or
	/// when called outside a Tokio runtime with the time driver.
	pub async fn RunWithRetry<TCapabilityProvider, TError, TOutput>(
		&self,

		Effect: Action::EffectActionRow<
			Arc<TCapabilityProvider>,
			TError,
			TOutput,
		>,

		MaximumRetries: u32,

		InitialDelay: std::time::Duration,
	) -> Result<TOutput, TError>
	where
		TCapabilityProvider: ?Sized + Send + Sync + 'static,
		<Self as Common::Environment::Has::EnvironmentHas>::EnvironmentType:
			Requires::EnvironmentRequires<TCapabilityProvider>,
		TError: From<Error_Common::ErrorCommon>
			+ Send
			+ Sync
			+ 'static
			+ std::fmt::Display,
		TOutput: Send + Sync + 'static, {
		let mut RetryCount = 0;

		let mut CurrentDelay = InitialDelay;

		while RetryCount <= MaximumRetries {
			match EffectRunTime::Run(self, Effect.clone()).await {
				Ok(Result) => return Ok(Result),

				Err(Error) => {
					if RetryCount == MaximumRetries {
						return Err(Error);
					}

					RetryCount += 1;

					dev_log!(
						"lifecycle",
						"warn: [ApplicationRunTime] Effect execution failed \
						 (attempt {}): {}. Retrying in {:?}...",
						RetryCount,
						Error,
						CurrentDelay
					);

					tokio::time::sleep(CurrentDelay).await;

					CurrentDelay *= 2;
				},
			}
		}

		Err(Error_Common::ErrorCommon::Unknown {
			Description: format!(
				"Effect execution failed after {} retries",
				MaximumRetries
			),
		}
		.into())
	}
}

use std::sync::Arc;

use Common::{
	Effect::{Action, RunTime::EffectRunTime},
	Environment::Requires::{self, EnvironmentRequires as _},
	Error::Common as Error_Common,
};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
