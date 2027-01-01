//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::RefreshChatModelSetForEnvironment: environment-based chat model-set refresh wrapper

/// Environment-based wrapper for callers that do not hold the managed
/// `ApplicationRunTime` (the generic-request dispatcher's provider
/// unregistration branch).
pub async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,
) {

	if let Some(RunTime) = Environment
		.ApplicationHandle
		.try_state::<Arc<ApplicationRunTime>>()
		.map(|State| State.inner().clone())

	{
		super::Models::ChatModels::RefreshChatModelSet::Fn(&RunTime).await;
	}
}

use std::sync::Arc;

use tauri::Manager;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
