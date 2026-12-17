//! # Mountain::RunTime::Execute::RunWithRetry
//!
//! ## What this is
//!
//! Retries a failing effect with exponential back-off, doubling the inter-
//! attempt delay after each failure to avoid overwhelming the recovering
//! system.
//!
//! ## What it refuses
//!
//! - Exhausted retries: the last error; zero retries: `Unknown` naming the
//!   retry count.

use std::sync::Arc;

use CommonLibrary::{
	Effect::{Action, RunTime::Trait},
	Environment::Requires::{self, Trait as _},
	Error::Common,
};

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

impl ApplicationRunTime {
	/// Runs with retry.
	pub async fn RunWithRetry<TCapabilityProvider, TError, TOutput>(
		&self,

		Effect:Action::Struct<Arc<TCapabilityProvider>, TError, TOutput>,

		MaximumRetries:u32,

		InitialDelay:std::time::Duration,
	) -> Result<TOutput, TError>
	where
		TCapabilityProvider: ?Sized + Send + Sync + 'static,
		<Self as CommonLibrary::Environment::Has::Trait>::EnvironmentType:
			Requires::Trait<TCapabilityProvider>,
		TError: From<Common::Enum> + Send + Sync + 'static + std::fmt::Display,
		TOutput: Send + Sync + 'static, {
		let mut RetryCount = 0;

		let mut CurrentDelay = InitialDelay;

		while RetryCount <= MaximumRetries {
			match Trait::Run(self, Effect.clone()).await {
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

		Err(Common::Enum::Unknown {
			Description:format!(
				"Effect execution failed after {} retries",
				MaximumRetries
			),
		}
		.into())
	}
}
