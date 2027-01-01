//! # LibraryMountain::Binary::Main::AppLifecycle::PostSetup: detached async post-setup services
//!
//! ## Contract
//!
//! - `Fn(AppHandle, Environment, Route, DirsReady)`: spawns the detached async
//!   post-setup sequence: awaits `DirsReady`, runs the extension scan, seeds
//!   the derived keybindings, then runs the single configuration merge, then
//!   starts the Vine gRPC server, which hands off the Air sidecar as a detached
//!   task, then starts the Cocoon or Grove sidecar (skipped when
//!   `Gate::IsLandDisabled()` or the route forbids them), then advances the
//!   lifecycle phase to Ready and schedules the 8 s / 15 s Restored/Eventually
//!   fallbacks. All extension hosts (`CocoonNode`, `CocoonInProcess`,
//!   `GroveWASM`, `WebWorker`, `ServerNode`, `None`) now have runnable launch
//!   paths in Mountain.
//! - `MUST` initialize the configuration once after the extension scan:
//!   `Loading::Load::Fn` builds its default layer from the generated
//!   `Land.ConfigurationModel/1` rows plus the scanned extensions' contributed
//!   configuration defaults (`Runtime::ExtensionDefaults`), and the single
//!   merge runs once before Vine and Cocoon start, so no post-scan re-merge is
//!   needed. Settings writes re-merge through their own update paths.
//! - `Disable=true` skips the Cocoon and Air sidecar spawns.
//! - `MUST NOT` preset the workspace-trust flag: the stock workbench trust flow
//!   owns the decision, Mountain's trust state starts untrusted and hydrates
//!   the persisted decision (`WorkspaceProvider::Trust`) or the user's prompt
//!   answer on the first trust provider call.
//!
//! ## Limits
//!
//! - Runs in a detached task; `Setup::Fn` returns before it finishes.
//!
//! Because: configuration merge, extension scan and sidecar startup are
//! long-running and must not block the Tauri setup hook.

/// Spawns the async post-setup sequence and lifecycle phase fallbacks.
pub fn Fn(
	PostSetupAppHandle: tauri::AppHandle,

	PostSetupEnvironment: Arc<MountainEnvironment>,

	PostSetupRoute: crate::Route::Record::RouteRecordRow,

	DirsReady: tokio::task::JoinHandle<()>,
) {
	// -------------------------------------------------------------------------
	// [Lifecycle] [PostSetup] Async initialization work
	// -------------------------------------------------------------------------
	Hosted::Execution::Spawn::Tauri(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			dev_log!("lifecycle", "[Lifecycle] [PostSetup] Starting...");

			// Unified core: `RouteCocoon` is compiled in every flavor, so the
			// runtime route adapter decides whether this flavor starts the Vine
			// server. Only routes whose extension host is Cocoon or whose
			// transport is Vine gRPC use it (the previous per-preset compile
			// selection had the same effect).
			let Uses_Vine_Server =
				crate::Route::Branch::Predicate::Uses_Vine_Server::Fn(
					&PostSetupRoute,
				);

			// Legacy Electron-compat routes (`Shell=Electron`,
			// `Transport=ElectronIPC`) have no runnable renderer path: Mountain
			// opens no window for them and Wind/Sky construct no `ElectronIPC`
			// transport. State that explicitly instead of implying an Electron
			// host was started.
			if PostSetupRoute.Shell
			== crate::Route::Dimension::Shell::Enum::DimensionShell::Electron
		{
			dev_log!(
				"lifecycle",

				"warn: [Route] Shell=Electron is a legacy Electron-compat label: no Electron runtime is launched, no window is opened and no ElectronIPC renderer transport is constructed; this profile is unsupported at runtime"
			);
		}

			#[cfg(feature = "Telemetry")]
			let PostSetupStart = crate::IPC::DevLog::NowNano::Fn();

			let AppStateForSetup =
				PostSetupEnvironment.ApplicationState.clone();

			TraceStep!("[Lifecycle] [PostSetup] AppState cloned.");

			// [Dirs] Gate on the background userdata-dir task: the first
			// configuration merge below reads User/settings.json, whose
			// default content is written in that task.
			let _ = DirsReady.await;

			// [Workspace] [Trust] No preset: trust starts untrusted like the
			// stock workbench and hydrates the persisted decision or prompt
			// answer from `WorkspaceProvider::Trust`.

			// Stage 1: extension scan, then the single configuration merge.
			// Defaults are the generated `Land.ConfigurationModel/1` rows plus
			// the scanned extensions' contributed configuration defaults
			// (`Runtime::ExtensionDefaults`), so the scan completes first; the
			// merge still runs once, before Vine and Cocoon start. User /
			// workspace / folder `settings.json` overrides and the memory layer
			// land here in scope precedence order.
			{
				// [Extensions] [ScanPaths]
				#[cfg(feature = "Telemetry")]
				let ExtScanStart = crate::IPC::DevLog::NowNano::Fn();

				#[cfg(not(feature = "ReactorRegistry"))]
				let _ = ScanPathConfigureFn(&AppStateForSetup);

				#[cfg(feature = "ReactorRegistry")]
				let _ = ScanPathConfigureFn(&AppStateForSetup).await;

				// [Extensions] [Scan]
				let _ = ExtensionPopulateFn(
					PostSetupAppHandle.clone(),
					&AppStateForSetup,
				)
				.await;

				otel_span!(
				Common::Generated::TelemetrySchema::Event::LifecycleExtensionsScan.ID(),

				ExtScanStart
			);
			}

			// [Keybinding] [Seed] Fold the derived built-in extension and
			// source keybindings from the generated contribution registry into
			// the keybinding state once, after the extension scan completed, so
			// every keybinding-state reader sees the derived built-ins at
			// startup.
			let _ =
				crate::Command::Keybinding::RegisterExtensionKeybindings::Seed(
					&AppStateForSetup.Feature.Keybindings,
				)
				.await;

			// [Config] - the single startup merge. Defaults are the generated
			// `Land.ConfigurationModel/1` rows plus the scanned extensions'
			// contributed configuration defaults
			// (`Runtime::ExtensionDefaults`).
			#[cfg(feature = "Telemetry")]
			let ConfigStart = crate::IPC::DevLog::NowNano::Fn();

			let _ = ConfigurationInitializeFn(&PostSetupEnvironment).await;

			otel_span!(
			Common::Generated::TelemetrySchema::Event::LifecycleConfigurationInitialize.ID(),

			ConfigStart
		);

			// Stage 2: Vine gRPC server start. The configuration merge
			// completed in stage 1 after the extension scan, so there is no
			// post-scan configuration re-merge. Vine only binds its listeners
			// and needs neither configuration nor scan. As soon as Vine is
			// listening, the Air sidecar is handed off as a detached task: Air
			// needs only Vine, so it starts while Cocoon runs and is never a
			// barrier that delays Cocoon. [Vine] [gRPC]
			#[cfg(feature = "RouteCocoon")]
			{
				if Uses_Vine_Server {
					#[cfg(feature = "Telemetry")]
					let VineStart = crate::IPC::DevLog::NowNano::Fn();

					let _ = VineStartFn(
					PostSetupAppHandle.clone(),

					Common::Generated::Endpoint::MountaingRPC_DefaultAddress
						.to_string(),

					Common::Generated::Endpoint::CocoongRPC_DefaultAddress
						.to_string(),
				)
				.await;

					otel_span!(
					Common::Generated::TelemetrySchema::Event::LifecycleVineStart.ID(),

					VineStart
				);
				} else {
					dev_log!(
						"lifecycle",
						"[Vine] [gRPC] skipped (route does not use the Vine server)"
					);
				}
			}

			#[cfg(not(feature = "RouteCocoon"))]
			{
				let _ = &PostSetupAppHandle;

				let _ = Uses_Vine_Server;

				dev_log!(
					"lifecycle",
					"[Vine] [gRPC] skipped (RouteCocoon feature off)"
				);
			}

			// [Air] [Sidecar] - daemon for updates / downloads / signing /
			// indexing / system monitoring. Air connects through the Vine
			// pool just started above and has no dependency on the
			// configuration merge or the extension scan. Spawn it as a
			// detached task so it starts without joining the Cocoon start
			// barrier. AirStart returns Ok(()) even on spawn failure (graceful
			// degradation - the workbench works without Air, just without those
			// background capabilities). Skipped under `Disable=true` for parity
			// with Cocoon.
			if Gate::IsLandDisabled() {
				dev_log!(
					"grpc",
					"[Air] [Start] Disable=true: Air spawn SKIPPED"
				);
			} else {
				let AirAppHandle = PostSetupAppHandle.clone();

				let AirEnvironment = PostSetupEnvironment.clone();

				Hosted::Execution::Spawn::Tauri(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						#[cfg(feature = "Telemetry")]
						let AirStartT0 = crate::IPC::DevLog::NowNano::Fn();

						let _ =
							AirStartFn(&AirAppHandle, &AirEnvironment).await;

						otel_span!(
					Common::Generated::TelemetrySchema::Event::LifecycleAirStart.ID(),

					AirStartT0
				);
					},
				);
			}

			// Stage 3: Cocoon. It connects to the Vine pool started in stage 2
			// and consumes the finished extension scan plus the merged
			// configuration from stage 1 for its init payload, so it starts
			// only after both stages have completed.
			//
			// [Cocoon] [Sidecar] - skipped when Disable=true so the
			// workbench loads without an extension host. Useful for
			// bisecting whether typing-input regressions originate in
			// Cocoon's gRPC handlers or upstream / Tauri / WKWebView.
			// [Grove] [Sidecar] - similar for Grove WASM extension host.
			let Spawns_Cocoon =
				crate::Route::Branch::Predicate::Spawns_Cocoon::Fn(
					&PostSetupRoute,
				);

			let Spawns_Grove =
				crate::Route::Branch::Predicate::Spawns_Grove::Fn(
					&PostSetupRoute,
				);

			if !Spawns_Cocoon && !Spawns_Grove {
				if !crate::Route::Branch::Predicate::Extension_Host_Available::Fn(
				&PostSetupRoute,
			) {
				dev_log!(
					"lifecycle",

					"warn: [Route] ExtensionHost=GroveWASM has no launch path in this configuration; extensions are disabled"
				);

				crate::FeatureAvailability::Fallback::Observe(
					"grove",

					Common::Domain::FeatureAvailability::Availability::Availability::Unavailable,

					Common::Domain::FeatureAvailability::Availability::Availability::Unavailable,

					"GroveWASM extension host has no launch path in this configuration",
				);
			}

				dev_log!(
					"cocoon",
					"[Route] ExtensionHost={}: extension host spawn SKIPPED",
					crate::Route::Dimension::ExtensionHost::As_Str::Fn(
						PostSetupRoute.ExtensionHost
					)
				);
			} else if Gate::IsLandDisabled() {
				dev_log!(
					"cocoon",
					"[Cocoon] [Start] Disable=true: extension host spawn SKIPPED \
				 (workbench will run without extensions)"
				);
			} else if Spawns_Grove {
				#[cfg(feature = "Telemetry")]
				let GroveStart = crate::IPC::DevLog::NowNano::Fn();

				let _ =
					GroveStartFn(&PostSetupAppHandle, &PostSetupEnvironment)
						.await;

				otel_span!(
				Common::Generated::TelemetrySchema::Event::LifecycleGroveStart
					.ID(),

				GroveStart
			);
			} else {
				#[cfg(feature = "Telemetry")]
				let CocoonStart = crate::IPC::DevLog::NowNano::Fn();

				let _ =
					CocoonStartFn(&PostSetupAppHandle, &PostSetupEnvironment)
						.await;

				otel_span!(
				Common::Generated::TelemetrySchema::Event::LifecycleCocoonStart
					.ID(),

				CocoonStart
			);
			}

			// [Lifecycle] [Phase] Advance Starting → Ready now that the gRPC
			// server + Cocoon sidecar + extension scan have all finished.
			// Wind's `TauriChannel("lifecycle").listen("onDidChangePhase")`
			// subscribers fire so long-running services can start pulling.
			#[cfg(not(feature = "ReactorLifecycle"))]
			AppStateForSetup
				.Feature
				.Lifecycle
				.AdvanceAndBroadcast(2, &PostSetupAppHandle);

			#[cfg(feature = "ReactorLifecycle")]
			AppStateForSetup
				.Feature
				.Lifecycle
				.AdvanceAndBroadcast(2, &PostSetupAppHandle)
				.await;

			crate::otel_event!(
			Common::Generated::TelemetrySchema::Event::MountainLifecyclePhase.ID(),

			&[
				(
					Common::Generated::TelemetrySchema::OTelAttributes::LifecyclePhase,

					"ready"
				),

				(
					Common::Generated::TelemetrySchema::OTelAttributes::LifecycleTransition,

					"starting->ready"
				)
			]
		);

			// Schedule a background transition to Restored (3), then Eventually
			// (4). Sky/Wind are the authoritative signal - they call
			// `lifecycle:advancePhase` over Tauri IPC when the workbench is
			// truly interactive (`Restored`) and when late-binding extensions
			// should stop blocking (`Eventually`). `AdvanceAndBroadcast`
			// rejects backwards/same-phase advances, so the timers below are
			// pure fallbacks: if Sky has already driven the phase, these become
			// no-ops and log nothing visible.
			//
			// The windows are deliberately generous - a debug-electron cold
			// boot with 98 extensions has been observed to finish its
			// `$activateByEvent("*")` burst at ~3.5 s on an M4 mini and
			// noticeably later on older hardware. The previous 2 s / 5 s
			// timings ran the risk of flipping Restored while the burst was
			// still in flight, which prematurely unblocked services gated on
			// "the editor is interactive". 8 s / 15 s keeps a safety margin
			// without visibly delaying late-binding extensions that
			// legitimately need Eventually to fire.
			let LifecycleStateClone =
				AppStateForSetup.Feature.Lifecycle.clone();

			let AppHandleForPhase = PostSetupAppHandle.clone();

			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					tokio::time::sleep(tokio::time::Duration::from_millis(
						8_000,
					))
					.await;

					if LifecycleStateClone.GetPhase() < 3 {
						dev_log!(
							"lifecycle",
							"[Lifecycle] [Fallback] Sky did not advance to Restored \
					 within 8s; Mountain auto-advancing (current phase={})",
							LifecycleStateClone.GetPhase()
						);

						#[cfg(not(feature = "ReactorLifecycle"))]
						LifecycleStateClone
							.AdvanceAndBroadcast(3, &AppHandleForPhase);

						#[cfg(feature = "ReactorLifecycle")]
						LifecycleStateClone
							.AdvanceAndBroadcast(3, &AppHandleForPhase)
							.await;

						crate::otel_event!(
					Common::Generated::TelemetrySchema::Event::MountainLifecyclePhase.ID(),

					&[
						(
							Common::Generated::TelemetrySchema::OTelAttributes::LifecyclePhase,

							"restored"
						),

						(
							Common::Generated::TelemetrySchema::OTelAttributes::LifecycleTransition,

							"fallback"
						)
					]
				);
					}

					tokio::time::sleep(tokio::time::Duration::from_millis(
						15_000,
					))
					.await;

					if LifecycleStateClone.GetPhase() < 4 {
						dev_log!(
							"lifecycle",
							"[Lifecycle] [Fallback] Sky did not advance to Eventually \
					 within 23s total; Mountain auto-advancing (current \
					 phase={})",
							LifecycleStateClone.GetPhase()
						);

						#[cfg(not(feature = "ReactorLifecycle"))]
						LifecycleStateClone
							.AdvanceAndBroadcast(4, &AppHandleForPhase);

						#[cfg(feature = "ReactorLifecycle")]
						LifecycleStateClone
							.AdvanceAndBroadcast(4, &AppHandleForPhase)
							.await;

						crate::otel_event!(
					Common::Generated::TelemetrySchema::Event::MountainLifecyclePhase.ID(),

					&[
						(
							Common::Generated::TelemetrySchema::OTelAttributes::LifecyclePhase,

							"eventually"
						),

						(
							Common::Generated::TelemetrySchema::OTelAttributes::LifecycleTransition,

							"fallback"
						)
					]
				);
					}
				},
			);

			// Hidden-until-ready safety reveal lives in `Window` right after
			// `WindowBuild` (scheduled before post-setup), so a slow
			// post-setup never delays or loses it.
			otel_span!(
			Common::Generated::TelemetrySchema::Event::LifecyclePostSetupComplete.ID(),

			PostSetupStart
		);

			dev_log!(
				"lifecycle",
				"[Lifecycle] [PostSetup] Complete. System ready."
			);
		},
	);
}

#[cfg(test)]
#[path = "PostSetup/Test.rs"]
mod Test;

use std::sync::Arc;

use crate::{
	Binary::{
		Host::Extension::{
			ExtensionPopulate::Fn as ExtensionPopulateFn,
			ScanPathConfigure::Fn as ScanPathConfigureFn,
		},
		Service::{
			AirStart::Start::Fn as AirStartFn,
			CocoonStart::Fn as CocoonStartFn,
			ConfigurationInitialize::Fn as ConfigurationInitializeFn,
			GroveStart::Fn as GroveStartFn,
		},
	},
	Environment::MountainEnvironment::MountainEnvironment,
	dev_log,
};
#[cfg(feature = "RouteCocoon")]
use crate::Binary::Service::VineStart::Fn as VineStartFn;
use super::super::Support::Gate;
