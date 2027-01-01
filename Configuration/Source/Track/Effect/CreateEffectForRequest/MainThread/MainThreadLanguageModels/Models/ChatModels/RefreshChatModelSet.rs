//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::ChatModels::RefreshChatModelSet: chat model-set refresh

/// Sends `ExtHostChatProvider$onChatModelsChange` only when the model-id set
/// changed, mirroring vanilla `MainThreadLanguageModels`' `equalSets` guard
/// that keeps metadata-only provider re-publishes from spinning listeners.
pub async fn Fn(run_time:&Arc<ApplicationRunTime>) {

	let State = &run_time
		.Environment
		.ApplicationState
		.Feature
		.MainThread
		.LanguageModels;

	let IDs = super::CollectChatModelIDs::Fn(run_time).await;

	let mut Previous:Vec<String> = State
		.SelectedModels
		.Get("chatModelIds")
		.and_then(|Value_| Value_.as_array().cloned())
		.map(|Items| {
			Items.iter().filter_map(Value::as_str).map(str::to_string).collect()
		})
		.unwrap_or_default();

	Previous.sort();

	Previous.dedup();

	if Previous == IDs {
		return;
	}

	crate::MainThreadWrite!(
		State.SelectedModels,

		Insert("chatModelIds".to_string(), json!(IDs))
	);

	super::NotifyChatModelsChanged::Fn().await;
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
