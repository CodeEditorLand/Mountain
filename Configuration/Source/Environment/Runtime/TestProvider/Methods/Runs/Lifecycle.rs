//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::Lifecycle: test-run profile and lifecycle methods
//!
//! Router for the test-run profile and lifecycle methods; each child owns one
//! method.

#[path = "CalculateRunStatus.rs"]
pub mod CalculateRunStatus;

#[path = "DefaultRunProfiles.rs"]
pub mod DefaultRunProfiles;

#[path = "DisposeTestRun.rs"]
pub mod DisposeTestRun;

#[path = "PublishDefaultRunProfiles.rs"]
pub mod PublishDefaultRunProfiles;

#[path = "RetainFinishedRunsAndDispose.rs"]
pub mod RetainFinishedRunsAndDispose;
