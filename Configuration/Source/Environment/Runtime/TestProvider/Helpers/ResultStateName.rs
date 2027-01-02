//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::ResultStateName: maps the extHost `TestResultState` numbers to camel-case names

/// Maps the extHost `TestResultState` numbers to camel-case names.
pub(crate) fn Fn(State: u64) -> &'static str {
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
