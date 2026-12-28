//! # CreateEffectForRequest::MainThread::Families::MainThreadChat::PromptFiles::PullPromptFileResources: prompt-file provider pull

/// Pulls one prompt-file provider's resources through Cocoon
/// `ExtHostChatProvider$providePromptFiles` (the ext host's
/// `ExtHostChatAgents2.$providePromptFiles(handle, type, context, token)`) and
/// merges them into the matching `Chat.*` registry (or the per-handle
/// `PromptFiles["<handle>:resources"]` slot for `prompt` type). Returns `true`
/// when the pull succeeded.
pub(in super::super) async fn Fn(
	run_time:&Arc<ApplicationRunTime>,

	State:&ChatState,

	Handle:&str,

	Type:&str,
) -> bool {

	let Provider = State.PromptFileProviders.Get(Handle).unwrap_or(Value::Null);

	let ExtensionID =
		Provider.get("extensionId").cloned().unwrap_or(Value::Null);

	let Items = match ProxyCocoon(
		run_time,

		IPCTarget::Enum::ExtHostChatProvider,

		"providePromptFiles",

		json!({
			"context": {},
			"handle": HandleValue(Handle),
			"type": Type,
		}),

		15000,
	)
	.await
	{
		Ok(Value::Array(Items)) => Items,

		Ok(Other) => {
			Other
				.get("value")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default()
		},

		Err(Error) => {
			dev_log!(
				"chat",

				"[MainThreadChat] providePromptFiles '{}' ({}) failed: {}",

				Handle,

				Type,

				Error
			);

			return false;
		},
	};

	let Resources:Vec<Value> = Items
		.iter()
		.map(|Item| NormalizePromptResource(Item, Type, &ExtensionID))
		.collect();

	if let Some(Registry) = PromptFileRegistry(State, Type) {
		// Drop the keys from the previous pull so a shrinking provider does not
		// leave stale resources behind.
		if let Some(Previous) = State
			.PromptFileProviders
			.Get(Handle)
			.and_then(|Entry| Entry.get("resourceKeys").cloned())
			.and_then(|Keys| Keys.as_array().cloned())

		{
			for Key in Previous {
				if let Some(Key) = Key.as_str() {
					crate::MainThreadWrite!(Registry, Remove(Key));
				}
			}
		}

		let mut Keys = Vec::new();

		for Resource in &Resources {
			if let Some(Key) = ResourceKey(Resource) {
				crate::MainThreadWrite!(
					Registry,

					Insert(Key.clone(), Resource.clone())
				);

				Keys.push(json!(Key));
			}
		}

		crate::MainThreadWrite!(
			State.PromptFileProviders,

			UpdateEntry(Handle, move |Entry| {
				Entry.insert("pulledAt".to_string(), json!(NowMillis()));

				Entry.insert(
					"resourceCount".to_string(),

					json!(Resources.len()),
				);

				Entry.insert("resourceKeys".to_string(), Value::Array(Keys));
			})
		);
	} else if Type == "prompt" {
		crate::MainThreadWrite!(
			State.PromptFiles,

			Insert(format!("{}:resources", Handle), Value::Array(Resources))
		);
	} else {
		return false;
	}

	true
}

use std::sync::Arc;

use Common::IPC::DTO::Target as IPCTarget;

use serde_json::{Value, json};

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ChatState::Struct as ChatState;

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;

use crate::Track::Effect::CreateEffectForRequest::Utilities::Proxy::ProxyCocoon;

use crate::dev_log;

use super::NormalizePromptResource::Fn as NormalizePromptResource;

use super::PromptFileRegistry::Fn as PromptFileRegistry;

use super::super::Resources::ResourceKey::Fn as ResourceKey;

use super::super::super::super::Utilities::{
	HandleValue::Fn as HandleValue,
	NowMillis::Fn as NowMillis,
};
