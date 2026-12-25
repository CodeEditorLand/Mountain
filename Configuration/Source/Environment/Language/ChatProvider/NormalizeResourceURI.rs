//! # LibraryMountain::Environment::Language::ChatProvider::NormalizeResourceURI: fn

/// Normalizes a resource record's `uri` field to the string the `Chat::DTO::*`
/// structs expect. The ext-host prompt-file providers and the vanilla
/// `MainThreadChatAgents2` DTOs send `uri` as URI components (with `scheme`/
/// `path`/`external`); the registry keeps that object shape for the ext host's
/// `URI.revive` on the way back, so the getters convert it at read time.
pub(crate) fn Fn(Stored:&Value) -> Value {
	let mut Record = Stored.clone();

	if let Some(Object) = Record.as_object_mut() {
		if let Some(URI) = Object.get("uri").cloned() {
			if !URI.is_string() {
				Object.insert(
					"uri".to_string(),
					json!(
						URI.get("external")
							.and_then(Value::as_str)
							.map(str::to_string)
							.or_else(|| {
								let Authority = URI
									.get("authority")
									.and_then(Value::as_str)
									.unwrap_or("");

								let Path = URI
									.get("path")
									.and_then(Value::as_str)
									.unwrap_or("");

								let mut Built = format!(
									"{}://{}{}",
									URI.get("scheme")
										.and_then(Value::as_str)
										.unwrap_or("file"),
									Authority,
									Path
								);

								if let Some(Query) =
									URI.get("query").and_then(Value::as_str)
								{
									if !Query.is_empty() {
										Built.push('?');

										Built.push_str(Query);
									}
								}

								if let Some(Fragment) =
									URI.get("fragment").and_then(Value::as_str)
								{
									if !Fragment.is_empty() {
										Built.push('#');

										Built.push_str(Fragment);
									}
								}

								Some(Built)
							})
							.unwrap_or_default()
					),
				);
			}
		}
	}

	Record
}

use Common::{Chat, Error::Common as Error_Common};

use async_trait::async_trait;

use serde::de::DeserializeOwned;

use serde_json::{Value, json};

use super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ChatState::Struct as ChatState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Struct as Registry;
