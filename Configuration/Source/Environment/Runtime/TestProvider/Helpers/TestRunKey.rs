//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::TestRunKey: key for a numeric-handle test run (`test-run-<N>`)

/// Key for a numeric-handle test run (`test-run-<N>`).
pub(crate) fn Fn(RunID: u32) -> String { format!("test-run-{}", RunID) }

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
