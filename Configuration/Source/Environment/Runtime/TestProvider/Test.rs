//! # LibraryMountain::Environment::Runtime::TestProvider::Test: tests

	/// Numeric-handle run keys and extHost state numbers keep their wire
	/// encoding.
	#[test]
	fn numeric_run_keys_and_state_numbers() {
		assert_eq!(TestRunKey(7), "test-run-7");

		assert_eq!(TestRunStatusNumber(&TestRunStatus::Enum::Queued), 1);

		assert_eq!(TestRunStatusNumber(&TestRunStatus::Enum::Running), 2);

		assert_eq!(TestRunStatusNumber(&TestRunStatus::Enum::Passed), 3);

		assert_eq!(TestRunStatusNumber(&TestRunStatus::Enum::Failed), 4);

		assert_eq!(TestRunStatusNumber(&TestRunStatus::Enum::Skipped), 5);

		assert_eq!(TestRunStatusNumber(&TestRunStatus::Enum::Errored), 6);

		assert_eq!(ResultStateName(6), "errored");

		assert_eq!(ResultStateName(99), "unset");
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
use super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
use crate::{RunTime::ApplicationRunTime::Struct as ApplicationRunTime, dev_log};

use super::Helpers::TestRunKey::Fn as TestRunKey;
use super::Helpers::ResultStateName::Fn as ResultStateName;
use super::Helpers::TestRunStatusNumber::Fn as TestRunStatusNumber;
use super::TestRunStatus;

	use super::*;
