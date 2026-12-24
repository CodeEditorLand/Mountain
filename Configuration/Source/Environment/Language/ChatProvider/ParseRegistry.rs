//! # LibraryMountain::Environment::Language::ChatProvider::ParseRegistry: fn

use Common::{Chat, Error::Common as Error_Common};
use async_trait::async_trait;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ChatState::Struct as ChatState;
use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Struct as Registry;
use super::NormalizeResourceUri;

/// Parses every value of `Registry` into `T`, reporting the first malformed
/// record with the registry name and key.
pub(super) fn Fn<T:DeserializeOwned>(
	Registry:&Registry,

	Name:&str,
) -> Result<Vec<T>, Error_Common::Enum> {
	let mut Out = Vec::new();

	for Key in Registry.Keys() {
		let Some(Stored) = Registry.Get(&Key) else {
			continue;
		};

		let Normalized = NormalizeResourceUri::Fn(&Stored);

		let Parsed =
			serde_json::from_value::<T>(Normalized).map_err(|Error| {
				Error_Common::Enum::SerializationError {
					Description:format!("{}['{}']: {}", Name, Key, Error),
				}
			})?;

		Out.push(Parsed);
	}

	Ok(Out)
}
