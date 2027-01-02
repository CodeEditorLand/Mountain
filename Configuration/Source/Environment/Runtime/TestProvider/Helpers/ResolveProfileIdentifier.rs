//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::ResolveProfileIdentifier: resolves the ext-host profile id for a provider-initiated run

/// Resolves the ext-host profile id for a provider-initiated run.
pub(crate) fn Fn(
	Environment: &MountainEnvironment,

	ControllerIdentifier: &str,

	TestRunRequest: &Value,
) -> String {
	let ProfileID = TestRunRequest
		.get("profileId")
		.or_else(|| TestRunRequest.get("profileID"))
		.or_else(|| TestRunRequest.get("profile"))
		.map(ProfileText)
		.unwrap_or_default();

	if !ProfileID.is_empty() {
		return ProfileID;
	}

	{
		let Prefix = format!("{}/", ControllerIdentifier);

		Environment
			.ApplicationState
			.Feature
			.MainThread
			.Testing
			.Profiles
			.Keys()
			.into_iter()
			.find_map(|Key| Key.strip_prefix(&Prefix).map(str::to_string))
			.unwrap_or_default()
	}
}

/// Reads a string/number profile id or `{ id }` object into text.
fn ProfileText(Value: &Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		Value::Object(Object) => {
			Object.get("id").map(ProfileText).unwrap_or_default()
		},

		_ => String::new(),
	}
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::ProfileText;

	#[test]
	fn reads_string_number_and_object_profile_ids() {
		assert_eq!(ProfileText(&json!(7)), "7");

		assert_eq!(ProfileText(&json!("7")), "7");

		assert_eq!(ProfileText(&json!({ "group": 2, "id": 9 })), "9");

		assert_eq!(ProfileText(&json!({ "id": "debug" })), "debug");

		assert_eq!(ProfileText(&json!(null)), "");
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

use crate::{
	Environment::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
