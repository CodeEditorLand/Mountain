//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::TestIDOf: leaf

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
/// Reads a test id from an item or result record.
pub(in crate::Environment::Runtime::TestProvider) fn Fn(Record:&Value, Fallback:&str) -> String {
	Record
		.get("id")
		.or_else(|| Record.get("extId"))
		.or_else(|| Record.get("testId"))
		.or_else(|| Record.get("testID"))
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.unwrap_or_else(|| Fallback.to_string())
}
