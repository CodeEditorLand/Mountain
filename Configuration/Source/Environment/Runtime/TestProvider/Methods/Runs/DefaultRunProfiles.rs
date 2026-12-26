//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::DefaultRunProfiles: leaf

impl MountainEnvironment {

	/// Builds the vanilla default-profile map (`controllerId -> profileId[]`)
	/// from the published profiles marked `isDefault`.
	pub(crate) fn DefaultRunProfiles(&self) -> Value {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let mut Profiles:serde_json::Map<String, Value> =
			serde_json::Map::new();

		for Key in State.Profiles.Keys() {
			let Some(Profile) = State.Profiles.Get(&Key) else {
				continue;
			};

			if !Profile
				.get("isDefault")
				.and_then(Value::as_bool)
				.unwrap_or(false)

			{
				continue;
			}

			let ControllerID = Profile
				.get("controllerId")
				.and_then(Value::as_str)
				.map(str::to_string)
				.or_else(|| {
					Key.split_once('/')
						.map(|(Controller, _)| Controller.to_string())
				})
				.unwrap_or_default();

			let ProfileID = Profile
				.get("profileId")
				.and_then(Value::as_str)
				.map(str::to_string)
				.or_else(|| {
					Key.split_once('/').map(|(_, Profile)| Profile.to_string())
				})
				.unwrap_or_default();

			if ControllerID.is_empty() || ProfileID.is_empty() {
				continue;
			}

			if let Value::Array(List) = Profiles
				.entry(ControllerID)
				.or_insert_with(|| Value::Array(Vec::new()))

			{
				if !List
					.iter()
					.any(|Each| Each.as_str() == Some(ProfileID.as_str()))

				{
					List.push(json!(ProfileID));
				}
			}
		}

		Value::Object(Profiles)
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC::{DTO::Target, Provider::Trait as _, SkyEvent},
	Testing,
	Testing::Trait as _,
};

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::{Emitter, Manager};

use super::super::super::super::super::super::MountainEnvironment::{
	MountainEnvironment,
	SubscriptionProvider,
};

use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
