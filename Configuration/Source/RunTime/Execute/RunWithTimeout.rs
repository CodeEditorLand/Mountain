//! # Mountain::RunTime::Execute::RunWithTimeout
//!
//! ## What this is
//!
//! Cancels an effect that exceeds a wall-clock budget: wraps `Run` in
//! `tokio::time::timeout` and converts the elapsed error into
//! `Error::Common::Enum::Unknown` naming the timeout.
//!
//! ## What it refuses
//!
//! - Effects exceeding `Timeout`: refused with `"Effect execution timed out
//!   after …"`.

use std::sync::Arc;

use CommonLibrary::{
	Effect::{Action, RunTime::Trait},
	Environment::Requires::{self, Trait as _},
	Error::Common,
};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

impl ApplicationRunTime {
	/// Runs with timeout.
	pub async fn RunWithTimeout<TCapabilityProvider, TError, TOutput>(
		&self,

		Effect:Action::Struct<Arc<TCapabilityProvider>, TError, TOutput>,

		Timeout:std::time::Duration,
	) -> Result<TOutput, TError>
	where
		TCapabilityProvider: ?Sized + Send + Sync + 'static,
		<Self as CommonLibrary::Environment::Has::Trait>::EnvironmentType:
			Requires::Trait<TCapabilityProvider>,
		TError: From<Common::Enum> + Send + Sync + 'static,
		TOutput: Send + Sync + 'static, {
		tokio::time::timeout(Timeout, Trait::Run(self, Effect)).await.map_err(
			|_| {
				Common::Enum::Unknown {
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
