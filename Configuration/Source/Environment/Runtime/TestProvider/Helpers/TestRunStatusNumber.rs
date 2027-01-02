//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::TestRunStatusNumber: maps a provider run status to the extHost `TestResultState` number

/// Maps a provider run status to the extHost `TestResultState` number.
pub(crate) fn Fn(
	Status: &TestRunStatus::TestProviderTestRunStatusEnumType,
) -> u64 {
	match Status {
		TestRunStatus::TestProviderTestRunStatusEnumType::Queued => 1,

		TestRunStatus::TestProviderTestRunStatusEnumType::Running => 2,

		TestRunStatus::TestProviderTestRunStatusEnumType::Passed => 3,

		TestRunStatus::TestProviderTestRunStatusEnumType::Failed => 4,

		TestRunStatus::TestProviderTestRunStatusEnumType::Skipped => 5,

		TestRunStatus::TestProviderTestRunStatusEnumType::Errored => 6,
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
	Environment::{
		MountainEnvironment::{MountainEnvironment, SubscriptionProvider},
		Runtime::TestProvider::TestRunStatus,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
