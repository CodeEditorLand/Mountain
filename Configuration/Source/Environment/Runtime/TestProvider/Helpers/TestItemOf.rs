//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::TestItemOf: leaf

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

use super::TestIDOf::Fn as TestIDOf;
use super::UriTextOf::Fn as UriTextOf;
use self::Fn as TestItemOf;
/// Converts a stored item record into the Common `TestItem` DTO.
pub(in crate::Environment::Runtime::TestProvider) fn Fn(Record:&Value) -> Testing::DTO::TestItem {
	let ID = TestIDOf(Record, "");

	let Label = Record
		.get("label")
		.and_then(Value::as_str)
		.unwrap_or(ID.as_str())
		.to_string();

	let URI = Record
		.get("uri")
		.or_else(|| Record.get("resource"))
		.and_then(UriTextOf);

	let Children = Record
		.get("children")
		.and_then(Value::as_array)
		.map(|Array| Array.iter().map(TestItemOf).collect())
		.unwrap_or_default();

	let Description =
		Record.get("description").and_then(Value::as_str).map(str::to_string);

	let SortText =
		Record.get("sortText").and_then(Value::as_str).map(str::to_string);

	let Range = Record.get("range").cloned().filter(|Each| !Each.is_null());

	let Error = Record.get("error").and_then(|Each| {
		Each.as_str().map(str::to_string).or_else(|| {
			Each.get("value").and_then(Value::as_str).map(str::to_string)
		})
	});

	Testing::DTO::TestItem {
		Children,

		Description,

		Error,

		ID,

		Label,

		Range,

		SortText,

		URI,
	}
}
