//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::TaskIDOf: leaf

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
/// Reads a task id (string, number or `{ external/value/path/id }` object)
/// into its string form; empty for `null` or an unsupported shape.
pub(in crate::Environment::Runtime::TestProvider) fn Fn(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		Value::Object(Object) => {
			Object
				.get("external")
				.or_else(|| Object.get("value"))
				.or_else(|| Object.get("path"))
				.or_else(|| Object.get("id"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}
