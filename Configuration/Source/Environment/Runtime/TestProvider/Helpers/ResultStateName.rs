//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::ResultStateName: leaf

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
/// Maps the extHost `TestResultState` numbers to camel-case names.
pub(in crate::Environment::Runtime::TestProvider) fn Fn(State:u64) -> &'static str {
	match State {
		1 => "queued",

		2 => "running",

		3 => "passed",

		4 => "failed",

		5 => "skipped",

		6 => "errored",

		_ => "unset",
	}
}
