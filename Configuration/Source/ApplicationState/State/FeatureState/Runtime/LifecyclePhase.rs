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
//! - Two storage modes share the same public read surface:
//!   - Default (`not(feature = "ReactorLifecycle")`): the current phase lives
//!     behind an `Arc<Mutex<Phase::LifecyclePhasePhaseType>>` and `PhaseNotify`
//!     is an `Arc<Notify>`; every method is synchronous.
//!   - `ReactorLifecycle`: the current phase is owned by one typed
//!     `Reactor::LifecycleReactor::LifecycleReactor` reached through a cheaply
//!     cloneable `Reactor::Handle::Handle`. There is no `Arc<Mutex<Phase>>` in
//!     this path. `GetPhase` stays synchronous and borrows the latest immutable
//!     `Arc<Reactor::Snapshot::Snapshot>` published to `Reactor::Latest` with
//!     no lock; `SetPhase` and `AdvanceAndBroadcast` are `async fn` typed
//!     commands sent to the owning actor, which advances its owned phase,
//!     publishes a new snapshot, wakes `PhaseNotify` waiters and only then
//!     replies. `Default` never spawns a task: the actor starts lazily on the
//!     first async write, so
//!     `LifecyclePhase::RuntimeLifecyclePhaseRow::default()` is valid outside a
//!     Tokio runtime. `PhaseNotify` stays the same shared `Arc<Notify>` handle
//!     in both modes.
//!
//! ## Reactor-mode signature changes
//!
//! - Under `ReactorLifecycle` the writers `SetPhase` and `AdvanceAndBroadcast`
//!   are `async fn`: each awaits its actor reply, so the transition (and the
//!   broadcast) is complete when the future resolves. Their default-mode
//!   signatures and bodies are unchanged. Direct callers in Mountain are
//!   adapted with `#[cfg]` branches in both modes.
//! - `GetPhase` keeps its synchronous signature in both modes.
//!
//! ## Limits
//!
//! - Does not propagate an emit failure; it is logged as a warning.
//! - An unknown phase number above 4 is labelled `"Unknown"`.
//! - Reactor mode starts at most one Tokio task for the lifecycle aggregate, on
//!   the first async write; a state that is only read never starts a task.
//! - Reactor mode wakes `PhaseNotify` waiters from the actor task only on an
//!   actual forward transition; `notify_waiters` stores no permit, so a waiter
//!   that registers after the transition still relies on its own re-check.

/// Tracks the current application lifecycle phase.
/// `PhaseNotify` fires every time the phase advances so `LifecycleWhenPhase`
/// can await it instead of polling at 100 ms intervals.
#[cfg(not(feature = "ReactorLifecycle"))]
#[derive(Clone)]
pub struct RuntimeLifecyclePhaseRow {
	/// Current lifecycle phase, starting at `Starting`.
	CurrentPhase: Arc<Mutex<Phase::LifecyclePhasePhaseType>>,

	/// Fired (notify_waiters) on every forward phase transition.
	pub PhaseNotify: Arc<Notify>,
}

/// Tracks the current application lifecycle phase.
///
/// `ReactorLifecycle` mode: `Handle` owns the lazily started lifecycle reactor
/// and `PhaseNotify` fires every time the actor applies a forward transition.
#[cfg(feature = "ReactorLifecycle")]
#[derive(Clone)]
pub struct RuntimeLifecyclePhaseRow {
	/// Handle to the typed lifecycle reactor; reads borrow the latest
	/// immutable snapshot and writes are typed commands.
	Handle: Reactor::Handle::Handle,

	/// Fired (notify_waiters) on every forward phase transition.
	pub PhaseNotify: Arc<Notify>,
}

pub mod Phase;

pub mod ImplDefault;

pub mod GetPhase;

pub mod SetPhase;

pub mod AdvanceAndBroadcast;

/// Typed lifecycle reactor (only compiled under `ReactorLifecycle`).
#[cfg(feature = "ReactorLifecycle")]
pub mod Reactor;

use std::sync::Arc;

#[cfg(not(feature = "ReactorLifecycle"))]
use parking_lot::Mutex;
use tokio::sync::Notify;
use Common::IPC::SkyEvent;

use crate::{
	IPC::SkyEmit::LogSkyEmit,
	Lifecycle::{Eventually, Ready, Restored, Starting},
	dev_log,
};
