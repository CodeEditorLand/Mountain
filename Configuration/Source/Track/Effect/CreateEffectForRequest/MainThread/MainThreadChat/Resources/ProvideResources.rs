//! # CreateEffectForRequest::MainThread::Families::MainThreadChat::Resources::ProvideResources: provide payload merge

/// Merges any resource array carried by a `provide*` payload into `Registry`
/// and returns the registry's current values.
///
/// Async so the write can await the registry actor under `ReactorMainThread`
/// and the returned values observe every merged resource; the default build
/// awaits nothing and calls the synchronous registry methods unchanged.
pub(in super::super) async fn Fn(
	Registry:&Registry,

	Parameters:&Value,
) -> Value {

	let Nested = Parameters
		.get(0)
		.and_then(|First| {
			First
				.get("value")
				.and_then(Value::as_array)
				.or_else(|| First.get("items").and_then(Value::as_array))
				.or_else(|| First.as_array())
		})
		.or_else(|| Parameters.get("value").and_then(Value::as_array))
		.or_else(|| Parameters.get("items").and_then(Value::as_array));

	let Items:Vec<Value> = match Nested {
		Some(Array) => Array.clone(),

		None => Parameters.as_array().cloned().unwrap_or_default(),
	};

	for Item in &Items {
		if let Some(Key) = ResourceKey(Item) {
			crate::MainThreadWrite!(Registry, Insert(Key, Item.clone()));
		}
	}

	Value::Array(Registry.Values())
}

use serde_json::Value;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Struct as Registry;

use super::ResourceKey::Fn as ResourceKey;
