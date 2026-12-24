//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers: test provider helper categories
//!
//! ## Categories
//!
//! - `Items` groups the test item and identifier leaves: `TestIDOf`,
//!   `TestItemOf`, `UriTextOf`, `TaskIDOf`, `TestRunKey` and
//!   `ResolveProfileIdentifier`.
//! - `Status` groups the controller, result-state and run-status leaves:
//!   `ControllerKnown`, `NowMillis`, `ResultStateName`, `RunStatusFromResults`
//!   and `TestRunStatusNumber`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Helpers::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Items;

pub mod Status;

pub use Items::*;

pub use Status::*;
