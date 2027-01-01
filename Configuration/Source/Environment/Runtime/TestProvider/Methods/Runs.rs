//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs: test run methods
//!
//! ## Categories
//!
//! - `Lifecycle` groups the test-run profile and lifecycle methods:
//!   `CalculateRunStatus`, `DefaultRunProfiles`, `DisposeTestRun`,
//!   `PublishDefaultRunProfiles` and `RetainFinishedRunsAndDispose`.
//! - `Results` groups the proxied-run and result-storage methods:
//!   `RunProxiedTests`, `StoreMainThreadResults`, `StoreTestResults` and
//!   `UpdateRunStatus`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Runs::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Lifecycle;

pub mod Results;

pub use Lifecycle::*;

pub use Results::*;
