//! # CreateEffectForRequest::MainThread::Families::MainThreadChat::PromptFiles::EnsurePromptFileResources: unpulled prompt-file provider sweep

/// Pulls every registered prompt-file provider of `Type` that has not been
/// pulled yet (the registration-time pull failed or the ext host was not
/// ready).
pub(in super::super) async fn Fn(
	run_time:&Arc<ApplicationRunTime>,

	State:&ChatState,

	Type:&str,
) {

	let Handles:Vec<String> = State
		.PromptFileProviders
		.Keys()
		.into_iter()
		.filter(|Key| {
			State
				.PromptFileProviders
				.Get(Key)
				.and_then(|Entry| {
					Entry
						.get("type")
						.and_then(Value::as_str)
						.map(|ProviderType| ProviderType == Type)
				})
				.unwrap_or(false)
		})
		.collect();

	for Handle in Handles {
		let Pulled = State
			.PromptFileProviders
			.Get(&Handle)
			.and_then(|Entry| Entry.get("pulledAt").cloned())
			.is_some();

		if !Pulled {
			PullPromptFileResources(run_time, State, &Handle, Type).await;
		}
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ChatState::Struct as ChatState;

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;

use super::PullPromptFileResources::Fn as PullPromptFileResources;
