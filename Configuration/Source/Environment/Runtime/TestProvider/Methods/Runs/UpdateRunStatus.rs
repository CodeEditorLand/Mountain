//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::UpdateRunStatus: sets the status of an active run and emits `TestRunStatusChanged`

impl MountainEnvironment {
	/// Sets the status of an active run and emits `TestRunStatusChanged`.
	///
	/// # Errors
	///
	/// Returns `TestRunNotFound` for an unknown run id and `IPCError` when the
	/// event cannot be emitted.
	pub(crate) async fn UpdateRunStatus(
		&self,

		RunIdentifier: &str,

		Status: TestRunStatus::TestProviderTestRunStatusEnumType,
	) -> Result<(), Error_Common::ErrorCommon> {
		#[cfg(not(feature = "ReactorTestProvider"))]
		let Outcome = {
			let mut StateGuard =
				self.ApplicationState.TestProviderState.write();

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
							Error_Common::ErrorCommon::IPCError {
								Description: format!(
									"Failed to emit test status change event: {}",
									Error
								),
							}
						})?;

					Ok(())
				},

				None => {
					Err(Error_Common::ErrorCommon::TestRunNotFound {
						RunIdentifier: RunIdentifier.to_string(),
					})
				},
			}
		};

		#[cfg(feature = "ReactorTestProvider")]
		let Outcome = {
			let Handle =
				self.ApplicationState.TestProviderState.read().Handle.clone();

			if !Handle.UpdateRunStatus(RunIdentifier, Status).await {
				return Err(Error_Common::ErrorCommon::TestRunNotFound {
					RunIdentifier: RunIdentifier.to_string(),
				});
			}

			self.ApplicationHandle
				.emit(
					SkyEvent::Enum::TestRunStatusChanged.AsStr(),
					json!({ "RunIdentifier": RunIdentifier, "Status": Status }),
				)
				.map_err(|Error| {
					Error_Common::ErrorCommon::IPCError {
						Description: format!(
							"Failed to emit test status change event: {}",
							Error
						),
					}
				})?;

			Ok(())
		};

		Outcome
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _, SkyEvent},
	Testing,
	Testing::QualityTesting as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use super::super::super::super::{
	super::super::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	TestRunStatus,
};
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
