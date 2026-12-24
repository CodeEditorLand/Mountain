//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::AdvanceAndBroadcast: AdvanceAndBroadcast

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
use crate::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Struct;
use crate::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Phase::Type as Phase;

impl Struct {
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
