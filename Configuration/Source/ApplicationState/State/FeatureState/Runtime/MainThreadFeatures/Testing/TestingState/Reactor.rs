//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState::Reactor: testing-state reactor tests
//!
//! ## Contract
//!
//! - `ReactorMainThread` mode: `TestingState::TestingTestingState` fields
//!   `Controllers`, `Items`, `Runs`, `Profiles`, `RunConfigs`, `Outputs`,
//!   `Coverage`, `Messages`, `Diffs`, `Retired` and `DiffSubscribers` are
//!   independent `Core::Reactor::Handle::Handle` actors, and `NextRunID` is an
//!   independent `Core::Reactor::IDCounterHandle::Handle` actor starting at 1.
//! - `RetainFinishedRuns` is async under `ReactorMainThread`: it awaits each
//!   typed removal so pruned runs and their outputs, coverage and messages are
//!   gone from the published snapshots on return.
//! - Tests here run only under `ReactorMainThread`; default-mode parity lives
//!   in `Core::Reactor::Test::DefaultModeCrudParity`.

#[cfg(test)]
mod Test;
