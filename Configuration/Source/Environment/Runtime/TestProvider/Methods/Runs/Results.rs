//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::Results: proxied-run and result-storage methods
//!
//! Router for the proxied-run and result-storage methods; each child owns one
//! method.

#[path = "RunProxiedTests.rs"]
pub mod RunProxiedTests;

#[path = "StoreMainThreadResults.rs"]
pub mod StoreMainThreadResults;

#[path = "StoreTestResults.rs"]
pub mod StoreTestResults;

#[path = "UpdateRunStatus.rs"]
pub mod UpdateRunStatus;
