//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::ResolveProfileIdentifier: leaf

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
use crate::Environment::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
use crate::{RunTime::ApplicationRunTime::Struct as ApplicationRunTime, dev_log};
/// Resolves the ext-host profile id for a provider-initiated run.
pub(in crate::Environment::Runtime::TestProvider) fn Fn(
	Environment:&MountainEnvironment,

	ControllerIdentifier:&str,

	TestRunRequest:&Value,
) -> String {
	TestRunRequest
		.get("profileId")
		.or_else(|| TestRunRequest.get("profileID"))
		.or_else(|| TestRunRequest.get("profile"))
		.and_then(|Each| {
			Each.as_str().or_else(|| Each.get("id").and_then(Value::as_str))
		})
		.map(str::to_string)
		.or_else(|| {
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
		})
		.unwrap_or_default()
}
