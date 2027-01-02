//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::RunStatusFromResults: derives a run status from its per-test results map

/// Derives a run status from its per-test results map. Shared with
/// `MainThreadTesting`, which used to carry an identical copy.
pub fn Fn(Results: &Value) -> &'static str {
	let Some(Map) = Results.as_object() else {
		return "passed";
	};

	let mut Failed = false;

	let mut Errored = false;

	let mut Skipped = 0usize;

	for Entry in Map.values() {
		match Entry.get("state").and_then(Value::as_u64).unwrap_or(0) {
			4 => Failed = true,

			6 => Errored = true,

			5 => Skipped += 1,

			_ => {},
		}
	}

	if Errored {
		"errored"
	} else if Failed {
		"failed"
	} else if Map.is_empty() {
		"passed"
	} else if Skipped == Map.len() {
		"skipped"
	} else {
		"passed"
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
