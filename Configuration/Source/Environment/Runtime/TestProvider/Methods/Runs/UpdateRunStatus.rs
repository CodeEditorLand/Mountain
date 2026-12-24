//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::UpdateRunStatus: leaf

use std::sync::Arc;
use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC::{DTO::Target, Provider::Trait as _, SkyEvent},
	Testing,
	Testing::Trait as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};
use super::super::super::super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
use crate::{RunTime::ApplicationRunTime::Struct as ApplicationRunTime, dev_log};

use super::super::super::super::TestRunStatus;
impl MountainEnvironment {
/// Sets the status of an active run and emits `TestRunStatusChanged`.
	///
	/// # Errors
	///
	/// Returns `TestRunNotFound` for an unknown run id and `IPCError` when the
	/// event cannot be emitted.
	pub(in crate::Environment::Runtime::TestProvider) async fn UpdateRunStatus(
		&self,

		RunIdentifier:&str,

		Status:TestRunStatus::Enum,
	) -> Result<(), Error_Common::Enum> {
		let mut StateGuard = self.ApplicationState.TestProviderState.write();

		match StateGuard.ActiveRuns.get_mut(RunIdentifier) {
			Some(TestRunRecord) => {
				TestRunRecord.Status = Status;

				drop(StateGuard);

				self.ApplicationHandle
					.emit(
						SkyEvent::Enum::TestRunStatusChanged.AsStr(),
						json!({ "RunIdentifier": RunIdentifier, "Status": Status }),
					)
					.map_err(|Error| {
						Error_Common::Enum::IPCError {
							Description:format!(
								"Failed to emit test status change event: {}",
								Error
							),
						}
					})?;

				Ok(())
			},

			None => {
				Err(Error_Common::Enum::TestRunNotFound {
					RunIdentifier:RunIdentifier.to_string(),
				})
			},
		}
	}
}
