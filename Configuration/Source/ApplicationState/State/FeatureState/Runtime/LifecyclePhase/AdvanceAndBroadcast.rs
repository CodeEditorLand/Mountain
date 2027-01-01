//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::AdvanceAndBroadcast: AdvanceAndBroadcast

#[cfg(not(feature = "ReactorLifecycle"))]
impl RuntimeLifecyclePhaseRow {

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

		let Label = PhaseLabel(NewPhase);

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

#[cfg(feature = "ReactorLifecycle")]
impl RuntimeLifecyclePhaseRow {

	/// Advance the phase and emit a `sky://lifecycle/phaseChanged` Tauri
	/// event so the workbench (subscribed via
	/// `TauriChannel("lifecycle").listen("onDidChangePhase")`) can gate
	/// long-running services (extension discovery, telemetry, heavy
	/// providers) until the editor is fully restored. Mirrors VS Code's
	/// `ILifecycleService.onDidChangePhase` signal.
	///
	/// # Reactor mode
	///
	/// Under `ReactorLifecycle` this is an `async fn`: it sends a typed
	/// `Advance` command to the lifecycle reactor and awaits the applied
	/// transition. It emits only when the actor actually advanced, using the
	/// `previous` phase returned by the actor. The default mode signature is
	/// synchronous.
	pub async fn AdvanceAndBroadcast<R:tauri::Runtime>(
		&self,

		NewPhase:Phase,

		ApplicationHandle:&tauri::AppHandle<R>,
	) {
		let Some(Transition) = self.Handle.Advance(NewPhase).await else {
			return;
		};

		let Previous = Transition.Previous;

		let Label = PhaseLabel(NewPhase);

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

use std::sync::Arc;

use parking_lot::Mutex;

use tokio::sync::Notify;

use Common::IPC::SkyEvent;

use crate::{
	ApplicationState::State::FeatureState::Runtime::LifecyclePhase::{
		Phase::{Label as PhaseLabel, LifecyclePhasePhaseType as Phase},
		RuntimeLifecyclePhaseRow,
	},
	IPC::SkyEmit::LogSkyEmit,
	Lifecycle::{Eventually, Ready, Restored, Starting},
	dev_log,
};
