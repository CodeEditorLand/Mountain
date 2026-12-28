//! # LibraryMountain::ApplicationState::State::TestProviderState::Reactor::TestHelpers: test record builders
//!
//! Shared constructors for the reactor unit tests. Only compiled in test
//! builds under `ReactorTestProvider`.

use std::time::Instant;

use bbtree::unsync::BBTreeMap;

use crate::Environment::TestProvider::{
	TestControllerState,
	TestResult,
	TestRun,
	TestRunStatus,
};

/// Builds a controller registration record with the provider defaults.
pub fn Controller(
	ControllerID:&str,

	Label:&str,

	SideCar:Option<&str>,
) -> TestControllerState::Struct {

	TestControllerState::Struct {
		ControllerIdentifier:ControllerID.to_string(),

		Label:Label.to_string(),

		SideCarIdentifier:SideCar.map(str::to_string),

		IsActive:true,

		SupportedTestTypes:vec!["unit".to_string(), "integration".to_string()],
	}
}

/// Builds a queued active-run record with no results.
pub fn Run(RunID:&str, ControllerID:&str) -> TestRun::Struct {

	TestRun::Struct {
		RunIdentifier:RunID.to_string(),

		ControllerIdentifier:ControllerID.to_string(),

		Status:TestRunStatus::Enum::Queued,

		StartedAt:Instant::now(),

		Results:BBTreeMap::new(),
	}
}

/// Builds a per-test result record.
pub fn ResultRecord(
	TestID:&str,

	Status:TestRunStatus::Enum,
) -> TestResult::Struct {

	TestResult::Struct {
		TestIdentifier:TestID.to_string(),

		FullName:format!("suite::{TestID}"),

		Status,

		DurationMs:Some(1),

		ErrorMessage:None,

		StackTrace:None,
	}
}
