//! # LibraryMountain::RunTime::Execute::RunWithTimeout: timeout-bounded execution
//!
//! ## Contract
//!
//! - `RunWithTimeout(Effect, Timeout) -> Result<TOutput, TError>`: wraps
//!   `Trait::Run` in `tokio::time::timeout` with a `Timeout` wall-clock budget.
//! - Refuses an effect exceeding `Timeout` with `Error_Common::Enum::Unknown`
//!   describing `Timeout` (mechanism: `Result` via `map_err`).
//!
//! ## Limits
//!
//! - Does not undo side effects already performed: on timeout the effect future
//!   is dropped, which cancels it only at its next await point.
//! - Does not convert the effect's own error: it propagates unchanged.

impl ApplicationRunTime {

	/// Runs `Effect` through `Trait::Run`, failing when it exceeds `Timeout`.
	///
	/// # Errors
	///
	/// Returns the effect's own error, or `Error_Common::Enum::Unknown` when
	/// `Timeout` elapses first.
	///
	/// # Panics
	///
	/// Panics when called outside a Tokio runtime with the time driver.
	pub async fn RunWithTimeout<TCapabilityProvider, TError, TOutput>(
		&self,

		Effect:Action::Struct<Arc<TCapabilityProvider>, TError, TOutput>,

		Timeout:std::time::Duration,
	) -> Result<TOutput, TError>
	where
		TCapabilityProvider: ?Sized + Send + Sync + 'static,

		<Self as Common::Environment::Has::Trait>::EnvironmentType:
			Requires::Trait<TCapabilityProvider>,

		TError: From<Error_Common::Enum> + Send + Sync + 'static,

		TOutput: Send + Sync + 'static, {
		tokio::time::timeout(Timeout, Trait::Run(self, Effect)).await.map_err(
			|_| {
				Error_Common::Enum::Unknown {
					Description:format!(
						"Effect execution timed out after {:?}",

						Timeout
					),
				}
				.into()
			},
		)?
	}
}

use std::sync::Arc;

use Common::{
	Effect::{Action, RunTime::Trait},
	Environment::Requires::{self, Trait as _},
	Error::Common as Error_Common,
};

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;
