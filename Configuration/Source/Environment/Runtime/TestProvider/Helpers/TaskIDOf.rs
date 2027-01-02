//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::TaskIDOf: reads a task id (string, number or `{ external/value/path/id }` object) into its string form; empty for `null` or an unsupported shape

/// Reads a task id (string, number or `{ external/value/path/id }` object)
/// into its string form; empty for `null` or an unsupported shape.
pub(crate) fn Fn(Value: &Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		Value::Object(Object) => {
			Object
				.get("external")
				.or_else(|| Object.get("value"))
				.or_else(|| Object.get("path"))
				.or_else(|| Object.get("id"))
				.map(Fn)
				.unwrap_or_default()
		},

		_ => String::new(),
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
