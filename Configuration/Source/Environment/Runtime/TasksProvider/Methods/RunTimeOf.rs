//! # LibraryMountain::Environment::Runtime::TasksProvider::Methods::RunTimeOf: leaf

use std::sync::Arc;
use Common::{
	Error::Common as Error_Common,
	Tasks,
	Tasks::DTO::{
		Task as TaskDTO,
		TaskExecution,
		TaskPresentationOptions,
		TaskScope,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Manager;
use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Task as TaskFlow,
	dev_log,
};
impl MountainEnvironment {
/// Returns the managed runtime, or an explicit IPC error when Mountain has
	/// not attached one.
	pub(in crate::Environment::Runtime::TasksProvider) fn RunTimeOf(&self) -> Result<Arc<ApplicationRunTime>, Error_Common::Enum> {
		self.ApplicationHandle
			.try_state::<Arc<ApplicationRunTime>>()
			.map(|State| State.inner().clone())
			.ok_or_else(|| {
				Error_Common::Enum::IPCError {
					Description:
						"TasksProvider: ApplicationRunTime is not managed"
							.to_string(),
				}
			})
	}
}
