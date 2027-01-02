//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::DefaultRunProfiles: builds the vanilla default-profile map (`controllerID -> profileId[]`) from the published profiles marked `isDefault`

impl MountainEnvironment {
	/// Builds the vanilla default-profile map (`controllerID -> profileId[]`)
	/// from the published profiles marked `isDefault`.
	pub(crate) fn DefaultRunProfiles(&self) -> Value {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let mut Profiles: serde_json::Map<String, Value> =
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
				.or_else(|| Profile.get("controllerID"))
				.and_then(Value::as_str)
				.map(str::to_string)
				.or_else(|| {
					Key.split_once('/')
						.map(|(Controller, _)| Controller.to_string())
				})
				.unwrap_or_default();

			let ProfileIDValue = Profile
				.get("profileId")
				.or_else(|| Profile.get("profileID"))
				.cloned()
				.unwrap_or_else(|| {
					Key.split_once('/')
						.map(|(_, Profile)| json!(Profile))
						.unwrap_or(Value::Null)
				});

			let ProfileID = TaskIDOf(&ProfileIDValue);

			if ControllerID.is_empty() || ProfileID.is_empty() {
				continue;
			}

			// Upstream `$setDefaultRunProfiles` maps controller ids to numeric
			// profile ids. Preserve the numeric form when the profile carries
			// one; fall back to the stored text for legacy string-only records.
			let ProfileIDValue = ProfileIDValue
				.as_u64()
				.map(Value::from)
				.or_else(|| ProfileID.parse::<u64>().ok().map(Value::from))
				.unwrap_or_else(|| json!(ProfileID));

			if let Value::Array(List) = Profiles
				.entry(ControllerID)
				.or_insert_with(|| Value::Array(Vec::new()))
			{
				if !List.iter().any(|Each| Each == &ProfileIDValue) {
					List.push(ProfileIDValue);
				}
			}
		}

		Value::Object(Profiles)
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _, SkyEvent},
	Testing,
	Testing::QualityTesting as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use super::super::super::super::{
	super::super::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	Helpers::TaskIDOf::Fn as TaskIDOf,
};
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
