//! # LibraryMountain::Environment::Language::CommentsProvider::Support::ThreadKeyForHandle: finds the registry key of the thread identified by `ThreadHandle`

/// Finds the registry key of the thread identified by `ThreadHandle`.
pub(crate) fn Fn(State: &ServiceState, ThreadHandle: u32) -> Option<String> {
	let Handle = ThreadHandle.to_string();

	for Key in State.CommentThreads.Keys() {
		if Key == Handle || Key.ends_with(&format!(":{}", Handle)) {
			return Some(Key);
		}

		if let Some(Stored) = State.CommentThreads.Get(&Key) {
			if Stored
				.get("threadHandle")
				.and_then(|Value_| {
					match Value_ {
						Value::String(Text) => Some(Text.clone()),

						Value::Number(Number) => Some(Number.to_string()),

						_ => None,
					}
				})
				.as_deref()
				== Some(Handle.as_str())
			{
				return Some(Key);
			}
		}
	}

	None
}

use std::sync::Arc;

use Common::{Comments, Error::Common as Error_Common};

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::{Emitter, Manager};

use super::super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::{
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::FeaturesServiceState as ServiceState,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
