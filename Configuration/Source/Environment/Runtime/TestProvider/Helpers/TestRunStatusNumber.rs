//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::TestRunStatusNumber: leaf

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

use crate::Environment::Runtime::TestProvider::TestRunStatus;
/// Maps a provider run status to the extHost `TestResultState` number.
pub(in crate::Environment::Runtime::TestProvider) fn Fn(Status:&TestRunStatus::Enum) -> u64 {
	match Status {
		TestRunStatus::Enum::Queued => 1,

		TestRunStatus::Enum::Running => 2,

		TestRunStatus::Enum::Passed => 3,

		TestRunStatus::Enum::Failed => 4,

		TestRunStatus::Enum::Skipped => 5,

		TestRunStatus::Enum::Errored => 6,
	}
}
