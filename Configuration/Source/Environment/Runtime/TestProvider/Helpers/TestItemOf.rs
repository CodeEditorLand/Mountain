//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::TestItemOf: converts a stored item record into the Common `TestItem` DTO

/// Converts a stored item record into the Common `TestItem` DTO.
pub(crate) fn Fn(Record: &Value) -> Testing::DTO::Item::TestItem::ItemTestItem {
	let ID = TestIDOf(Record, "");

	let Label = Record
		.get("label")
		.and_then(Value::as_str)
		.unwrap_or(ID.as_str())
		.to_string();

	let URI = Record
		.get("uri")
		.or_else(|| Record.get("resource"))
		.and_then(URITextOf);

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

	Testing::DTO::Item::TestItem::ItemTestItem {
		Children,

		Description,

		Error: Record.get("error").and_then(|Each| {
			Each.as_str().map(str::to_string).or_else(|| {
				Each.get("value").and_then(Value::as_str).map(str::to_string)
			})
		}),

		ID,

		Label,

		Range,

		SortText,

		URI,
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
use super::{TestIDOf::Fn as TestIDOf, URITextOf::Fn as URITextOf};
use self::Fn as TestItemOf;
