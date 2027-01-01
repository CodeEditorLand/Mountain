//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::RefreshEmbeddingModelSetForEnvironment: environment-based embedding model-set refresh wrapper

/// Environment-based wrapper for callers that do not hold the managed
/// `ApplicationRunTime` (the `LanguageModel::RegisterEmbeddingsProvider`
/// trait path).
pub async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,
) {

	if let Some(RunTime) = Environment
		.ApplicationHandle
		.try_state::<Arc<ApplicationRunTime>>()
		.map(|State| State.inner().clone())

	{
		super::Models::Embeddings::RefreshEmbeddingModelSet::Fn(&RunTime).await;
	}
}

use std::sync::Arc;

use tauri::Manager;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
