//! # LibraryMountain::IPC::ReactorCoverage::Test: ReactorCoverage unit tests
//!
//! Leaves: `RulesClassifySyntheticCommands`,
//! `PlanFallsBackWhenImplementationMissing`, `NotificationVersusRequest`,
//! `GapRingIsBounded` and `AliasDispatchIsStructured`.
//!
//! All tests are pure classification/registry checks: no Tauri application,
//! Cocoon sidecar or network connection is required.

mod AliasDispatchIsStructured;

mod GapRingIsBounded;

mod NotificationVersusRequest;

mod PlanFallsBackWhenImplementationMissing;

mod RulesClassifySyntheticCommands;
