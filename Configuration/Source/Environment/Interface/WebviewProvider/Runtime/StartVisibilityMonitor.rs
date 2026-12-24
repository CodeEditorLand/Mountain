//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::StartVisibilityMonitor: fn

use serde_json::{Value, json};
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewRuntime::Struct as WebviewRuntime,
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct as WebviewState,
	dev_log,
};
use super::EnsureRuntime;
use super::NowMilliseconds;
use super::PauseScript;
use super::ResumeScript;

/// Starts the visibility monitor task for `Handle` and stores its abort handle
/// in the runtime entry.
pub(in crate::Environment::Interface::WebviewProvider) fn Fn(
	env:&MountainEnvironment,

	Handle:String,

	Window:tauri::WebviewWindow<tauri::Wry>,
) {
	EnsureRuntime::Fn(env, &Handle);

	let Webviews = env.ApplicationState.Feature.Webviews.clone();

	let HandleForTask = Handle.clone();

	let Task = tokio::spawn(async move {
		let mut Interval =
			tokio::time::interval(std::time::Duration::from_millis(500));

		let mut LastVisible = Window.is_visible().unwrap_or(true);

		loop {
			Interval.tick().await;

			let Visible = Window.is_visible().unwrap_or(false);

			if Visible == LastVisible {
				continue;
			}

			LastVisible = Visible;

			let Paused = !Visible;

			let Now = NowMilliseconds::Fn();

			let _ = Webviews.UpdateRuntime(&HandleForTask, |Runtime| {
				Runtime.Paused = Paused;

				Runtime.Performance.VisibilityChanges =
					Runtime.Performance.VisibilityChanges.saturating_add(1);

				Runtime.Performance.LastActivityAtMs = Now;

				if Paused {
					Runtime.Performance.PauseStartedAtMs = Now;
				} else if Runtime.Performance.PauseStartedAtMs > 0 {
					Runtime.Performance.PausedDurationMs = Runtime
						.Performance
						.PausedDurationMs
						.saturating_add(Now.saturating_sub(
							Runtime.Performance.PauseStartedAtMs,
						));

					Runtime.Performance.PauseStartedAtMs = 0;
				}
			});

			let Script = if Paused { PauseScript::Fn() } else { ResumeScript::Fn() };

			if let Err(Error) = Window.eval(Script) {
				dev_log!(
					"extensions",
					"warn: [WebviewProvider] pause/resume eval failed for {}: \
					 {}",
					HandleForTask,
					Error
				);
			}
		}
	});

	let Abort = Task.abort_handle();

	let _ = env.ApplicationState.Feature.Webviews.UpdateRuntime(
		&Handle,
		|Runtime| {
			Runtime.Monitor = Some(Abort);
		},
	);
}
