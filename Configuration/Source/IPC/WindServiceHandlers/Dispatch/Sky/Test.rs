//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Sky::Test: replay guard tests
//!
//! Verifies that `ReplaySCMGroups` and `ReplayTerminals` release their
//! state-map guard before emitting; the suite refuses a replay that holds
//! the guard across `emit`.
//!
//! Leaves: `ReplaySCMGroupsSurvivesAListenerThatReentersTheGuard`,
//! `ReplayTerminalsSurvivesAListenerThatReentersTheGuard`. `Support` holds the
//! shared replay timeout bound and the SCM groups state alias.

/// Shared replay-test fixtures: the timeout bound and the groups state alias.
mod Support;

/// A replay of SCM groups survives a listener that re-enters the guard.
mod ReplaySCMGroupsSurvivesAListenerThatReentersTheGuard;

/// A replay of active terminals survives a listener that re-enters the guard.
mod ReplayTerminalsSurvivesAListenerThatReentersTheGuard;
