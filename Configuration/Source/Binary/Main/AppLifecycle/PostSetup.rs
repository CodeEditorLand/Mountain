//! # LibraryMountain::Binary::Main::AppLifecycle::PostSetup: detached async post-setup services
//!
//! ## Contract
//!
//! - `Fn(AppHandle, Environment, Route, DirsReady)`: spawns the detached async
//!   post-setup sequence: awaits `DirsReady`, trusts the local workspace, runs
//!   configuration pass 1 in parallel with extension scan, then configuration
//!   re-merge in parallel with Vine gRPC start, which hands off the Air sidecar
//!   as a detached task, then the Cocoon sidecar (skipped when
//!   `Gate::IsLandDisabled()` or the route forbids them), then advances the
//!   lifecycle phase to Ready and schedules the 8 s / 15 s Restored/Eventually
//!   fallbacks. A route whose extension host is unavailable
//!   (`Extension_Host_Available::Fn` is false, currently `GroveWASM`) logs an
//!   explicit experimental/unavailable warning and records a `grove` fallback
//!   notice instead of implying an extension host was started.
//! - `Disable=true` skips the Cocoon and Air sidecar spawns.
//!
//! ## Limits
//!
//! - Runs in a detached task; `Setup::Fn` returns before it finishes.
//!
//! Because: configuration, extension scan and sidecar startup are long-running
//! and must not block the Tauri setup hook.

/// Spawns the async post-setup sequence and lifecycle phase fallbacks.
pub fn Fn(
	PostSetupAppHandle:tauri::AppHandle,

	PostSetupEnvironment:Arc<MountainEnvironment>,

	PostSetupRoute:crate::Route::Record::Struct,

	DirsReady:tauri::async_runtime::JoinHandle<()>,
) {

	// -------------------------------------------------------------------------
	// [Lifecycle] [PostSetup] Async initialization work
	// -------------------------------------------------------------------------
	tauri::async_runtime::spawn(async move {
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
		// transport. State that explicitly instead of implying an Electron host
		// was started.
		if PostSetupRoute.Shell
			== crate::Route::Dimension::Shell::Enum::Enum::Electron
		{
			dev_log!(
				"lifecycle",

				"warn: [Route] Shell=Electron is a legacy Electron-compat label: no Electron runtime is launched, no window is opened and no ElectronIPC renderer transport is constructed; this profile is unsupported at runtime"
			);
		}

		#[cfg(feature = "Telemetry")]
		let PostSetupStart = crate::IPC::DevLog::NowNano::Fn();

		let AppStateForSetup = PostSetupEnvironment.ApplicationState.clone();

		TraceStep!("[Lifecycle] [PostSetup] AppState cloned.");

		// [Dirs] Gate on the background userdata-dir task: the first
		// configuration merge below reads User/settings.json, whose
		// default content and trust-key injection happen in that task.
		let _ = DirsReady.await;

		// [Workspace] [Trust] Desktop app - trust local workspace by default
		#[cfg(not(feature = "ReactorWorkspaceState"))]
		AppStateForSetup.Workspace.SetTrustStatus(true);

		#[cfg(feature = "ReactorWorkspaceState")]
		AppStateForSetup.Workspace.SetTrustStatus(true).await;

		// Stage 1: configuration pass 1 ∥ extension scan. Independent -
		// the merge reads settings.json files while the scan walks
		// extension directories into `ScannedExtensions`.
		tokio::join!(
			async {
				// [Config]
				// First-pass merge runs against the (still-populating)
				// `ScannedExtensions` map. User / workspace
				// `settings.json` overrides land here, but extension
				// `contributes.configuration.properties[*].default` keys
				// cannot be relied on yet. Without a second pass after
				// the scan, `getConfiguration('git').get('enabled')`
				// returns undefined, vscode.git's `_activate` takes the
				// `if (!enabled) return;` short-circuit, and the SCM
				// viewlet stays empty even though Cocoon successfully
				// activated the extension. The second pass below repairs
				// this without disturbing the existing initial merge
				// that the rest of bootstrap depends on.
				#[cfg(feature = "Telemetry")]
				let ConfigStart = crate::IPC::DevLog::NowNano::Fn();

				let _ = ConfigurationInitializeFn(&PostSetupEnvironment).await;

				otel_span!(
					Common::Generated::TelemetrySchema::Event::LifecycleConfigInitialize.Id(),

					ConfigStart
				);
			},

			async {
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
					Common::Generated::TelemetrySchema::Event::LifecycleExtensionsScan.Id(),

					ExtScanStart
				);
			}
		);

		// Stage 2: configuration re-merge ∥ Vine gRPC server start. The
		// re-merge reads defaults from the generated typed configuration model
		// (`Generated_ConfigurationModel`, compiled into the binary) rather
		// than walking scanned extension manifests; Vine only binds its
		// listeners and needs neither configuration nor scan. As soon as Vine
		// is listening, the Air sidecar is handed off as a detached task: Air
		// needs only Vine, so it starts while the re-merge tail and Cocoon run,
		// and it is never a barrier that delays Cocoon.
		tokio::join!(
			async {
				// [Config] [Re-merge] - run the merge a second time after the
				// extension scan. `CollectDefaultConfigurations` seeds the
				// default layer from the generated `Land.ConfigurationModel/1`
				// tables (`git.enabled = true`, `git.path = null`,
				// `git.autoRepositoryDetection = true`, plus every other
				// generated manifest default and language-scoped
				// `configurationDefaults` row); it never walks extension
				// manifests at runtime. User / workspace overrides applied
				// during the first pass are preserved because the merge order
				// is Default → User → Workspace and the cached User/Workspace
				// JSON files are re-read each call.
				#[cfg(feature = "Telemetry")]
				let ConfigRemergeStart = crate::IPC::DevLog::NowNano::Fn();

				let _ = ConfigurationInitializeFn(&PostSetupEnvironment).await;

				otel_span!(
					Common::Generated::TelemetrySchema::Event::LifecycleConfigRemergeAfterExtensionScan.Id(),

					ConfigRemergeStart
				);
			},

			async {
				// [Vine] [gRPC]
				#[cfg(feature = "RouteCocoon")]
				{
					if Uses_Vine_Server {
						#[cfg(feature = "Telemetry")]
						let VineStart = crate::IPC::DevLog::NowNano::Fn();

						let _ = VineStartFn(
							PostSetupAppHandle.clone(),

							Common::Generated::Endpoint::MountainGRPC_DefaultAddress
								.to_string(),

							Common::Generated::Endpoint::CocoonGRPC_DefaultAddress
								.to_string(),
						)
						.await;

						otel_span!(
							Common::Generated::TelemetrySchema::Event::LifecycleVineStart.Id(),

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
				// configuration re-merge or the extension scan. Spawn it as a
				// detached task so it starts before the re-merge tail finishes
				// without joining the Cocoon start barrier. AirStart returns
				// Ok(()) even on spawn failure (graceful degradation - the
				// workbench works without Air, just without those background
				// capabilities). Skipped under `Disable=true` for parity with
				// Cocoon.
				if Gate::IsLandDisabled() {
					dev_log!(
						"grpc",

						"[Air] [Start] Disable=true: Air spawn SKIPPED"
					);
				} else {
					let AirAppHandle = PostSetupAppHandle.clone();

					let AirEnvironment = PostSetupEnvironment.clone();

					tauri::async_runtime::spawn(async move {
						#[cfg(feature = "Telemetry")]
						let AirStartT0 = crate::IPC::DevLog::NowNano::Fn();

						let _ =
							AirStartFn(&AirAppHandle, &AirEnvironment).await;

						otel_span!(
							Common::Generated::TelemetrySchema::Event::LifecycleAirStart.Id(),

							AirStartT0
						);
					});
				}
			}
		);

		// Stage 3: Cocoon. It connects to the Vine pool started in stage 2 and
		// consumes the finished extension scan (stage 1) plus the re-merged
		// configuration (stage 2) for its init payload, so it starts only
		// after both stages have completed.
		//
		// [Cocoon] [Sidecar] - skipped when Disable=true so the
		// workbench loads without an extension host. Useful for
		// bisecting whether typing-input regressions originate in
		// Cocoon's gRPC handlers or upstream / Tauri / WKWebView.
		if !crate::Route::Branch::Predicate::Spawns_Cocoon::Fn(&PostSetupRoute)

		{
			if !crate::Route::Branch::Predicate::Extension_Host_Available::Fn(
				&PostSetupRoute,
			) {
				dev_log!(
					"lifecycle",

					"warn: [Route] ExtensionHost=GroveWASM is experimental/unavailable: no runnable Grove host is launched (the Grove crate has no gRPC server or extension-host protocol client and Mountain has no Grove spawn path); extensions are disabled"
				);

				crate::FeatureAvailability::Fallback::Observe(
					"grove",

					Common::Domain::FeatureAvailability::Availability::Availability::Unavailable,

					Common::Domain::FeatureAvailability::Availability::Availability::Unavailable,

					"GroveWASM extension host is experimental/unavailable: no runnable Grove host is launched",
				);
			}

			dev_log!(
				"cocoon",

				"[Route] ExtensionHost={}: Cocoon spawn SKIPPED",

				crate::Route::Dimension::ExtensionHost::As_Str::Fn(
					PostSetupRoute.ExtensionHost
				)
			);
		} else if Gate::IsLandDisabled() {
			dev_log!(
				"cocoon",

				"[Cocoon] [Start] Disable=true: Cocoon spawn SKIPPED \
				 (workbench will run without extensions)"
			);
		} else {
			#[cfg(feature = "Telemetry")]
			let CocoonStart = crate::IPC::DevLog::NowNano::Fn();

			let _ =
				CocoonStartFn(&PostSetupAppHandle, &PostSetupEnvironment).await;

			otel_span!(
				Common::Generated::TelemetrySchema::Event::LifecycleCocoonStart
					.Id(),

				CocoonStart
			);
		}

		// [Lifecycle] [Phase] Advance Starting → Ready now that the gRPC
		// server + Cocoon sidecar + extension scan have all finished. Wind's
		// `TauriChannel("lifecycle").listen("onDidChangePhase")` subscribers
		// fire so long-running services can start pulling.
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
			Common::Generated::TelemetrySchema::Event::MountainLifecyclePhase.Id(),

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
		// rejects backwards/same-phase advances, so the timers below are pure
		// fallbacks: if Sky has already driven the phase, these become no-ops
		// and log nothing visible.
		//
		// The windows are deliberately generous - a debug-electron cold
		// boot with 98 extensions has been observed to finish its
		// `$activateByEvent("*")` burst at ~3.5 s on an M4 mini and
		// noticeably later on older hardware. The previous 2 s / 5 s
		// timings ran the risk of flipping Restored while the burst was
		// still in flight, which prematurely unblocked services gated on
		// "the editor is interactive". 8 s / 15 s keeps a safety margin
		// without visibly delaying late-binding extensions that legitimately
		// need Eventually to fire.
		let LifecycleStateClone = AppStateForSetup.Feature.Lifecycle.clone();

		let AppHandleForPhase = PostSetupAppHandle.clone();

		tauri::async_runtime::spawn(async move {
			tokio::time::sleep(tokio::time::Duration::from_millis(8_000)).await;

			if LifecycleStateClone.GetPhase() < 3 {
				dev_log!(
					"lifecycle",

					"[Lifecycle] [Fallback] Sky did not advance to Restored \
					 within 8s; Mountain auto-advancing (current phase={})",
					LifecycleStateClone.GetPhase()
				);

				#[cfg(not(feature = "ReactorLifecycle"))]
				LifecycleStateClone.AdvanceAndBroadcast(3, &AppHandleForPhase);

				#[cfg(feature = "ReactorLifecycle")]
				LifecycleStateClone
					.AdvanceAndBroadcast(3, &AppHandleForPhase)
					.await;

				crate::otel_event!(
					Common::Generated::TelemetrySchema::Event::MountainLifecyclePhase.Id(),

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

			tokio::time::sleep(tokio::time::Duration::from_millis(15_000))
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
				LifecycleStateClone.AdvanceAndBroadcast(4, &AppHandleForPhase);

				#[cfg(feature = "ReactorLifecycle")]
				LifecycleStateClone
					.AdvanceAndBroadcast(4, &AppHandleForPhase)
					.await;

				crate::otel_event!(
					Common::Generated::TelemetrySchema::Event::MountainLifecyclePhase.Id(),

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
		});

		// Hidden-until-ready safety reveal lives in `Window` right after
		// `WindowBuild` (scheduled before post-setup), so a slow
		// post-setup never delays or loses it.
		otel_span!(
			Common::Generated::TelemetrySchema::Event::LifecyclePostSetupComplete.Id(),

			PostSetupStart
		);

		dev_log!(
			"lifecycle",

			"[Lifecycle] [PostSetup] Complete. System ready."
		);
	});
}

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
		},
	},
	Environment::MountainEnvironment::MountainEnvironment,
	dev_log,
};

#[cfg(feature = "RouteCocoon")]
use crate::Binary::Service::VineStart::Fn as VineStartFn;

use super::super::Support::Gate;
