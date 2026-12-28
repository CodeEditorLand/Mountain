//! # LibraryMountain::IPC::ReactorObservation::Test: ReactorObservation unit tests
//!
//! Leaves: `AttributesSnapshot`, `CountersAndNotifications`,
//! `NotificationClassification`, `UnlistedCommand`, `BoundedState`,
//! `SnapshotAndReset`, `SpanLabelsForOutcome`, `DiagnosticsReport`, `Discards`
//! and `UnifiedObservation`.
//!
//! All tests are pure observation checks: no Tauri application, Cocoon sidecar
//! or network connection is required.

use std::sync::{Mutex, MutexGuard};

mod AttributesSnapshot;

mod BoundedState;

mod CountersAndNotifications;

mod DiagnosticsReport;

mod Discards;

mod NotificationClassification;

mod SnapshotAndReset;

mod SpanLabelsForOutcome;

mod UnifiedObservation;

mod UnlistedCommand;

/// Serializes tests that touch process-wide observation state.
static SERIAL:Mutex<()> = Mutex::new(());

/// Acquire the module test lock, recovering poisoning.
fn Serial() -> MutexGuard<'static, ()> {

	SERIAL.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}
