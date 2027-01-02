//! # MountainComposition::Tauri::Asset_Proactor::Test: Asset_Proactor unit tests
//!
//! ## Contract
//!
//! - One leaf per test; `Fixture::Fn` builds the small source-tree fixture and
//!   `Tree::Fn` snapshots a tree as sorted `(relative slash path, bytes)` rows.
//!
//! ## Limits
//!
//! - Tests use only temporary directories under the system temp directory and
//!   remove them when they finish.

mod Fixture;

mod Tree;

mod MaterializeMatchesSynchronousTreeAndSecondRunSkipsEverything;

mod PlanCommandExpandsSourcesDeterministicallyAndSkipsWithoutSky;

mod OversizedPlanIsRefusedWithoutCopying;

mod OptionsNormalizeClampsEveryBound;

mod InvalidateSupersedesQueuedJobAndLateCompletionIsStale;

mod CancelSettlesTheJobAsCancelled;

mod ZeroTimeoutSettlesTheJobTimedOut;

mod CopyModeWritesFilesWithoutPruningOrManifest;

mod IdenticalConcurrentStartsCoalesceOntoOneJob;
