//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase: where startup has reached
//!
//! ## Contract
//!
//! - `Phase`: `u8` phase number taken from the generated `Lifecycle` consts
//!   (`Starting`, `Ready`, `Restored`, `Eventually`).
//! - `GetPhase() -> Phase`: returns the current phase.
//! - `SetPhase(<NewPhase>) -> ()`: advances only when `<NewPhase>` is greater
//!   than the current phase, then wakes all `PhaseNotify` waiters.
//! - `MUST NOT` move backwards: `SetPhase` ignores any lower or equal phase.
//! - `AdvanceAndBroadcast(<NewPhase>, <ApplicationHandle>) -> ()`: advances and
//!   emits `sky://lifecycle/phaseChanged` with label, phase and previous.
//!
//! ## Limits
//!
//! - Does not propagate an emit failure; it is logged as a warning.
//! - An unknown phase number above 4 is labelled `"Unknown"`.

use std::sync::Arc;
use parking_lot::Mutex;
use tokio::sync::Notify;
use Common::IPC::SkyEvent;
use crate::IPC::SkyEmit::LogSkyEmit;
use crate::Lifecycle::Eventually;
use crate::Lifecycle::Ready;
use crate::Lifecycle::Restored;
use crate::Lifecycle::Starting;
use crate::dev_log;

/// Tracks the current application lifecycle phase.
/// `PhaseNotify` fires every time the phase advances so `LifecycleWhenPhase`
/// can await it instead of polling at 100 ms intervals.
#[derive(Clone)]
pub struct Struct {
	/// Current lifecycle phase, starting at `Starting`.
	CurrentPhase:Arc<Mutex<Phase::Type>>,

	/// Fired (notify_waiters) on every forward phase transition.
	pub PhaseNotify:Arc<Notify>,
}

pub mod Phase;
pub mod ImplDefault;
pub mod GetPhase;
pub mod SetPhase;
pub mod AdvanceAndBroadcast;
