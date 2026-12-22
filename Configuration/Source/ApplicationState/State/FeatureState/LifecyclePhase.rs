//! # LibraryMountain::ApplicationState::State::FeatureState::LifecyclePhase: where startup has reached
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

use crate::{
	IPC::SkyEmit::LogSkyEmit,
	Lifecycle::{Eventually, Ready, Restored, Starting},
	dev_log,
};

/// Application lifecycle phases (mirrors VS Code LifecyclePhase), derived
/// from the generated `Lifecycle` consts.
pub type Phase = u8;

/// Tracks the current application lifecycle phase.
/// `PhaseNotify` fires every time the phase advances so `LifecycleWhenPhase`
/// can await it instead of polling at 100 ms intervals.
#[derive(Clone)]
pub struct LifecyclePhaseState {

	/// Current lifecycle phase, starting at `Starting`.
	CurrentPhase:Arc<Mutex<Phase>>,

	/// Fired (notify_waiters) on every forward phase transition.
	pub PhaseNotify:Arc<Notify>,
}

impl Default for LifecyclePhaseState {

	fn default() -> Self {
		dev_log!(
			"lifecycle",

			"[LifecyclePhaseState] Initializing default lifecycle state \
			 (phase Starting)..."
		);

		Self {
			CurrentPhase:Arc::new(Mutex::new(Starting)),

			PhaseNotify:Arc::new(Notify::new()),
		}
	}
}

impl LifecyclePhaseState {

	/// Return the current lifecycle phase.
	pub fn GetPhase(&self) -> Phase { *self.CurrentPhase.lock() }

	/// Advance the lifecycle phase. Only advances forward - never backwards.
	pub fn SetPhase(&self, NewPhase:Phase) {
		let mut Guard = self.CurrentPhase.lock();

		if NewPhase > *Guard {
			dev_log!(
				"lifecycle",

				"[LifecyclePhaseState] Phase advanced: {} → {}",

				*Guard,
				NewPhase
			);

			*Guard = NewPhase;

			// Wake all `LifecycleWhenPhase` waiters immediately.
			self.PhaseNotify.notify_waiters();
		}
	}

	/// Advance the phase and emit a `sky://lifecycle/phaseChanged` Tauri
	/// event so the workbench (subscribed via
	/// `TauriChannel("lifecycle").listen("onDidChangePhase")`) can gate
	/// long-running services (extension discovery, telemetry, heavy
	/// providers) until the editor is fully restored. Mirrors VS Code's
	/// `ILifecycleService.onDidChangePhase` signal.
	pub fn AdvanceAndBroadcast<R:tauri::Runtime>(
		&self,

		NewPhase:Phase,

		ApplicationHandle:&tauri::AppHandle<R>,
	) {
		// `LogSkyEmit` carries the `tauri::Emitter` trait import internally.
		let Previous = self.GetPhase();

		if NewPhase <= Previous {
			return;
		}

		self.SetPhase(NewPhase);

		let Label = match NewPhase {
			Starting => "Starting",

			Ready => "Ready",

			Restored => "Restored",

			Eventually => "Eventually",

			_ => "Unknown",
		};

		match LogSkyEmit(
			ApplicationHandle,

			SkyEvent::Enum::LifecyclePhaseChanged.AsStr(),

			serde_json::json!({
				"label": Label,
				"phase": NewPhase,
				"previous": Previous,
			}),
		) {
			Ok(()) => {},

			Err(Error) => {
				dev_log!(
					"lifecycle",

					"warn: [LifecyclePhaseState] sky://lifecycle/phaseChanged \
					 emit failed: {}",
					Error
				)
			},
		}
	}
}
