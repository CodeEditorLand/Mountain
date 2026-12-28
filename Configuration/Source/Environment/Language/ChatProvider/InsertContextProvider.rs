//! # LibraryMountain::Environment::Language::ChatProvider::InsertContextProvider: fn

/// Inserts a chat context-provider record keyed by its ext-host handle.
pub(crate) fn Fn(
	State:&ChatState,

	ProviderID:String,

	ProviderHandle:u32,

	SideCarIdentifier:String,

	Kind:&str,

	Selector:Value,
) {

	crate::MainThreadWriteSync!(
		State.ContextProviders,

		Insert(
			ProviderHandle.to_string(),

			json!({
				"handle": ProviderHandle,

				"id": ProviderID,

				"kind": Kind,

				"registeredAt": NowMillis::Fn(),

				"selector": Selector,

				"sidecar": SideCarIdentifier,
			}),
		)
	);
}

use Common::{Chat, Error::Common as Error_Common};

use async_trait::async_trait;

use serde::de::DeserializeOwned;

use serde_json::{Value, json};

use super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ChatState::Struct as ChatState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Struct as Registry;

use super::NowMillis;
