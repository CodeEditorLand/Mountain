//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::TestIDOf: reads a test id from an item or result record

/// Reads a test id from an item or result record.
pub(crate) fn Fn(Record: &Value, Fallback: &str) -> String {
	for Key in
		["id", "ID", "extId", "extID", "testId", "testID", "TestIdentifier"]
	{
		let Some(Field) = Record.get(Key) else {
			continue;
		};

		let Text = match Field {
			Value::String(Text) => Text.clone(),

			Value::Number(Number) => Number.to_string(),

			Value::Object(Object) => {
				Object
					.get("id")
					.map(|Each| {
						match Each {
							Value::String(Text) => Text.clone(),

							Value::Number(Number) => Number.to_string(),

							_ => String::new(),
						}
					})
					.unwrap_or_default()
			},

			_ => String::new(),
		};

		if !Text.is_empty() {
			return Text;
		}
	}

	Fallback.to_string()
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
