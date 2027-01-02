//! # LibraryMountain::Environment::Language::CommentsProvider::Emit::CommentsSnapshot: builds the full comment-state seed snapshot Sky mirrors on install

/// Builds the full comment-state seed snapshot Sky mirrors on install.
///
/// The reply shape matches Sky's `__CEL_COMMENTS_SEED__`/`cel:comments:seed`
/// seed: `{ controllers, threads, activeThread }`. Every controller carries
/// its stored metadata plus the commenting ranges keyed by its handle; every
/// thread is `{ controllerHandle, threadHandle, thread }` where `thread` is the
/// stored snapshot (the same value `EmitCommentsChanged` sends per mutation).
/// `activeThread` is the first stored thread flagged `visible: true`, or
/// `null` when none is revealed.
pub fn Fn(Environment: &MountainEnvironment) -> Value {
	let State = &Environment.ApplicationState.Feature.MainThread.Services;

	let mut Controllers: Vec<Value> = Vec::new();

	for Key in State.CommentControllers.Keys() {
		let Some(Stored) = State.CommentControllers.Get(&Key) else {
			continue;
		};

		let mut Entry = if Stored.is_object() {
			Stored.clone()
		} else {
			json!({ "value": Stored })
		};

		if let Some(Object) = Entry.as_object_mut() {
			Object.insert("handle".to_string(), json!(Key.clone()));

			if let Some(Ranges) = State.CommentingRanges.Get(&Key) {
				Object.insert("ranges".to_string(), Ranges);
			}
		}

		Controllers.push(Entry);
	}

	let mut Threads: Vec<Value> = Vec::new();

	let mut ActiveThread: Option<Value> = None;

	for Key in State.CommentThreads.Keys() {
		let Some(Stored) = State.CommentThreads.Get(&Key) else {
			continue;
		};

		let ControllerHandle = Stored
			.get("controllerHandle")
			.and_then(Value::as_str)
			.map(str::to_string)
			.unwrap_or_else(|| ControllerOfKey::Fn(&Key));

		let ThreadHandle = match Stored.get("threadHandle") {
			Some(Value::String(Text)) => Text.clone(),

			Some(Value::Number(Number)) => Number.to_string(),

			_ => {
				Key.split_once(':')
					.map(|(_, Handle)| Handle.to_string())
					.unwrap_or_else(|| Key.clone())
			},
		};

		if ActiveThread.is_none()
			&& Stored.get("visible").and_then(Value::as_bool) == Some(true)
		{
			ActiveThread = Some(json!({
				"controllerHandle": ControllerHandle.clone(),
				"threadHandle": ThreadHandle.clone(),
			}));
		}

		Threads.push(json!({
			"controllerHandle": ControllerHandle,
			"thread": Stored,
			"threadHandle": ThreadHandle,
		}));
	}

	json!({
		"activeThread": ActiveThread.unwrap_or(Value::Null),
		"controllers": Controllers,
		"threads": Threads,
	})
}

use std::sync::Arc;

use Common::{Comments, Error::Common as Error_Common};

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::{Emitter, Manager};

use super::super::super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::{
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::FeaturesServiceState as ServiceState,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};

use super::super::super::ControllerOfKey;
