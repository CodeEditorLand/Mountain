//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Sky::Test: replay guard tests
//!
//! Verifies that `ReplayTerminals` releases its state-map guard before
//! emitting; the suite refuses a replay that holds the guard across `emit`.
//!
//! Leaves: `ReplayTerminalsSurvivesAListenerThatReentersTheGuard`. `Support`
//! holds the shared replay timeout bound.

/// Shared replay-test fixtures: the timeout bound.
mod Support;

/// A replay of active terminals survives a listener that re-enters the guard.
mod ReplayTerminalsSurvivesAListenerThatReentersTheGuard;
