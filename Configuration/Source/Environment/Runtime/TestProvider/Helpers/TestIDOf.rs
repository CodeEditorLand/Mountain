//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::TestIDOf: leaf

/// Reads a test id from an item or result record.
pub(crate) fn Fn(Record:&Value, Fallback:&str) -> String {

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
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC::{DTO::Target, Provider::Trait as _, SkyEvent},
	Testing,
	Testing::Trait as _,
};

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::{Emitter, Manager};

use crate::{
	Environment::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
