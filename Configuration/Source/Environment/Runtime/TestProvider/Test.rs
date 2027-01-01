//! # LibraryMountain::Environment::Runtime::TestProvider::Test: tests

/// Numeric-handle run keys and extHost state numbers keep their wire
/// encoding.
#[test]
fn numeric_run_keys_and_state_numbers() {
	assert_eq!(TestRunKey(7), "test-run-7");

	assert_eq!(
		TestRunStatusNumber(
			&TestRunStatus::TestProviderTestRunStatusEnumType::Queued
		),
		1
	);

	assert_eq!(
		TestRunStatusNumber(
			&TestRunStatus::TestProviderTestRunStatusEnumType::Running
		),
		2
	);

	assert_eq!(
		TestRunStatusNumber(
			&TestRunStatus::TestProviderTestRunStatusEnumType::Passed
		),
		3
	);

	assert_eq!(
		TestRunStatusNumber(
			&TestRunStatus::TestProviderTestRunStatusEnumType::Failed
		),
		4
	);

	assert_eq!(
		TestRunStatusNumber(
			&TestRunStatus::TestProviderTestRunStatusEnumType::Skipped
		),
		5
	);

	assert_eq!(
		TestRunStatusNumber(
			&TestRunStatus::TestProviderTestRunStatusEnumType::Errored
		),
		6
	);

	assert_eq!(ResultStateName(6), "errored");

	assert_eq!(ResultStateName(99), "unset");
}

/// Upstream test/profile ids (`extId`, `testId`, numeric profile ids) and
/// legacy Mountain aliases normalize to the same text.
#[test]
fn upstream_test_and_profile_ids_normalize() {
	let Ext = json!({
		"extId": "controller\u{0000}suite\u{0000}case",
		"label": "case",
	});

	assert_eq!(
		TestIDOf(&Ext, "fallback"),
		"controller\u{0000}suite\u{0000}case"
	);

	assert_eq!(TestIDOf(&json!({ "extID": "legacy" }), "fallback"), "legacy");

	assert_eq!(
		TestIDOf(&json!({ "TestIdentifier": "provider-case" }), "fallback"),
		"provider-case"
	);

	assert_eq!(TestIDOf(&json!({ "id": 42 }), "fallback"), "42");

	assert_eq!(
		TestIDOf(&json!({ "testId": "update-case" }), "fallback"),
		"update-case"
	);

	assert_eq!(TaskIDOf(&json!(7)), "7");

	assert_eq!(TaskIDOf(&json!({ "group": 2, "id": 9 })), "9");

	assert_eq!(TaskIDOf(&json!("run")), "run");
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

use super::{
	super::super::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	Helpers::{
		ResultStateName::Fn as ResultStateName,
		TaskIDOf::Fn as TaskIDOf,
		TestIDOf::Fn as TestIDOf,
		TestRunKey::Fn as TestRunKey,
		TestRunStatusNumber::Fn as TestRunStatusNumber,
	},
	TestRunStatus,
	*,
};
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
