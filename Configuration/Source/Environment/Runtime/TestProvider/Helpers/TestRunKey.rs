//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::TestRunKey: leaf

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
/// Key for a numeric-handle test run (`test-run-<N>`).
pub(in crate::Environment::Runtime::TestProvider) fn Fn(RunID:u32) -> String { format!("test-run-{}", RunID) }
