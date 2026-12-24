//! # LibraryMountain::Environment::Runtime::TasksProvider::Methods::RunTimeOf: leaf

impl MountainEnvironment {
/// Returns the managed runtime, or an explicit IPC error when Mountain has
	/// not attached one.
	pub(crate) fn RunTimeOf(&self) -> Result<Arc<ApplicationRunTime>, Error_Common::Enum> {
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

use std::sync::Arc;
use Common::{
	Error::Common as Error_Common,
	Tasks,
	Tasks::DTO::Execution::Task::Struct as TaskDTO,
	Tasks::DTO::Execution::TaskExecution::Struct as TaskExecution,
	Tasks::DTO::Option::TaskPresentationOptions::Struct as TaskPresentationOptions,
	Tasks::DTO::Option::TaskScope::Enum as TaskScope,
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
