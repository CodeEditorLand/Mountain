//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch::LaunchAndManageCocoonSideCar: launch and wire Cocoon
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: AppHandle, Environment: Arc<MountainEnvironment>)
//!   -> Result<(), Error_Common::Enum>`: resolves the bundle, sweeps stale
//!   Cocoon processes against the resolved Node image and bootstrap script
//!   through `Hosted::Platform::Process::Sweep::Sweep_Listener::Fn`, spawns the
//!   sidecar through the shared `Hosted::Platform::Process::Supervisor` with a
//!   declarative `ChildSpecification` named `"cocoon"` (owned lease, shutdown
//!   order 20, `Immediate` readiness, bounded exponential restart policy 1 s →
//!   16 s with `MaxRestartAttempts` and `RestartWindowSeconds`, correlated
//!   event/log sink), resets the health monitor, installs the respawn closure
//!   through `With_Respawn` and starts the shared health tick.
//! - `MUST` install the shared exit hook before spawning so a later panic or
//!   exit releases every owned lease, and the supervisor `MUST` attach the
//!   lease immediately after spawn (in its spawn observer, before any IO
//!   forwarding or await) so descendants created by the sidecar stay inside the
//!   Windows job object; a failed attachment is logged through the
//!   `Lease_Failed` event and the hard-kill tree fallback still applies.
//! - `MUST` clear the extension file-system provider registry
//!   (`Environment::FileSystemProvider::Registry::Lookup::Clear::Fn`) and the
//!   reserved subscription registry
//!   (`Environment::MountainEnvironment::SubscriptionProvider::ClearAll::Fn`)
//!   before spawning so a restarted or reloaded extension host starts with no
//!   stale scheme entries or listener handles.
//! - `MUST` also clear the shared extension-storage watch registry
//!   (`Environment::Transport::StorageProvider::WatchExtensionStorage::Clear`)
//!   and the extension sync-key registry
//!   (`Environment::Transport::StorageProvider::Sync::ClearSyncKeys::Fn`)
//!   before spawning so the fresh host starts with no watched extension ids or
//!   sync keys recorded by the previous host.
//! - `MUST` also clear the ext-host terminal ownership map
//!   (`Environment::Runtime::TerminalProvider::Extensions::ClearExtHostTerminals::Fn`),
//!   every registered language provider
//!   (`ApplicationState::State::ExtensionState::ProviderRegistration::Clear`)
//!   and reset the provider-handle counter
//!   (`ApplicationState::State::ExtensionState::ExtensionRegistry::ResetProviderHandle`)
//!   before spawning, so the fresh host owns no terminal mapping, provider
//!   registration or handle left by the previous host.
//! - The correlated sink preserves the historical process log and health lines:
//!   `Spawned` logs the spawn/lease lines, `Exited` clears the extension-storage
//!   watch, sync-key and terminal ownership registries, logs the crash line,
//!   adds the `ProcessCrashed` health issue and logs the health score,
//!   `Restart_Scheduled` logs the scheduling line, `Restart_Refused` logs
//!   suppression/exhaustion, and `Respawn_Started`/`Respawn_Settled`/
//!   `Respawn_Skipped` map to the historical `[CocoonRestart]` lines.
//! - Spawns a detached task that calls
//!   `Vine::Client::Connection::ConnectToSideCar::Fn("cocoon-main",
//!   "http://127.0.0.1:<CocoongRPCPort>")`, letting the Vine client own the
//!   retry/backoff loop until Cocoon binds; a failure is logged as degraded
//!   via `dev_log`. Once connected, the task pushes the real language registry
//!   through `LanguageFeatureProvider::NotifyLanguageIDs` (`$acceptLanguageIds`)
//!   so the ext host's `vscode.languages.getLanguages()` is not empty; because
//!   the gRPC listener accepts before the vanilla ext host handshake installs
//!   the reverse bridge, the idempotent push is repeated across a short
//!   handshake window.
//! - Once connected, the task also announces the resolved default and
//!   automation terminal profiles through
//!   `TerminalProvider::Profiles::Launch::SendDefaultProfileAtInit::Fn`
//!   (`$acceptDefaultProfile`) and repeats the idempotent push across the same
//!   handshake window, so the ext host starts with the real default shell
//!   before the first terminal create; an unaccepted announcement is logged as
//!   a warning.
//! - Refuses a missing bundle with `FileSystemNotFound` and spawn failures with
//!   `IPCError` naming the resolved Node path and source (mechanism:
//!   `Result`/`map_err`).
//! - Writes `CocoonInitData.json` as compact JSON on the Tokio filesystem
//!   driver: pretty-printing the ~0.9 MB payload doubled its size and
//!   indentation work, and the synchronous write blocked a runtime worker while
//!   Cocoon was waiting to spawn.
//!
//! ## Limits
//!
//! - Does not await the `cocoon-main` connection or send the legacy init
//!   handshake; the sidecar self-handshakes over RPCProtocol.
//! - Does not gate the connect on the route record; the caller
//!   (`InitializeCocoon` / the `ExtensionHostCocoon` feature) owns whether
//!   Cocoon runs.
//! - Does not await the health monitor task or guarantee restarts on failure;
//!   the supervisor's restart policy and the respawn worker installed by
//!   `With_Respawn` own respawn. A respawn rebuilds the full specification
//!   through this function so the environment, init data file and stale sweep
//!   are refreshed every attempt.

/// Launches the Cocoon sidecar, forwards its IO and starts health monitoring
/// and restart wiring.
///
/// # Errors
///
/// Returns `FileSystemNotFound` when the bootstrap bundle is missing and
/// `IPCError` when the Node process cannot be spawned.
pub(crate) async fn Fn(
	ApplicationHandle: AppHandle,

	Environment: Arc<MountainEnvironment>,
) -> Result<(), Error_Common::ErrorCommon> {
	Hosted::Platform::Process::Ownership::Install_Exit_Hook::Fn();

	let ScriptPath = super::ResolveBootstrapScript::Fn(&ApplicationHandle)?;

	// Release the previous extension-host session scope before spawning the
	// next generation: file-system providers, reserved subscriptions,
	// shared-storage watches, sync keys and ext-host terminal ownership. The
	// same phase action is ordered by `RunTime::Lifecycle`.
	super::super::Lifecycle::ReleaseSessionScope::Fn();

	// A fresh extension host owns no language providers or provider handles
	// yet: drop the dead host's provider registrations and handle counter
	// before spawning.

	#[cfg(not(feature = "ReactorExtensionState"))]
	let _ = Environment.ApplicationState.Extension.ProviderRegistration.Clear();

	#[cfg(feature = "ReactorExtensionState")]
	let _ = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.Clear()
		.await;

	#[cfg(not(feature = "ReactorRegistry"))]
	Environment.ApplicationState.Extension.Registry.ResetProviderHandle();

	#[cfg(feature = "ReactorRegistry")]
	Environment.ApplicationState.Extension.Registry.ResetProviderHandle().await;

	dev_log!(
		"cocoon",
		"[CocoonManagement] Cleared extension file-system provider registry \
		 for fresh Cocoon"
	);

	dev_log!(
		"cocoon",
		"[CocoonManagement] Cleared reserved subscription registry for fresh \
		 Cocoon"
	);

	// Resolve the Node binary via NodeResolver (shipped -> version managers
	// -> homebrew -> PATH). Overridable via `Pick=/absolute/path/to/node`.
	let ResolvedNodeBinary =
		NodeResolver::Resolve::ResolveNodeBinary::Fn::Fn(&ApplicationHandle);

	// Zombie-Cocoon sweep: a prior Mountain may have exited without killing
	// its child, leaving the stale node process holding the gRPC port. Only a
	// listener whose image, command line and creation time verify as an older
	// Cocoon of this bootstrap is terminated; any other listener is reported
	// and left running.
	super::SweepStaleCocoon::Fn::Fn(
		super::super::Contract::CocoongRPCPort::Const,
		&ResolvedNodeBinary.Path,
		&ScriptPath,
	);

	let ScanPaths =
		Environment.ApplicationState.Extension.Registry.GetExtensionScanPaths();

	let mut CocoonEnvironment =
		super::BuildCocoonEnvironment::Fn(&ApplicationHandle, &ScanPaths);

	// Hand the workspace folders, extensions and environment paths Mountain
	// already knows to Cocoon. Without this the extension host synthesizes an
	// empty workspace (`workspace: null`) and extensions such as `vscode.git`
	// boot with zero folders. A failure to construct or write the payload is
	// non-fatal: Cocoon then falls back to its own synthesized init data.
	match crate::ProcessManagement::InitializationData::ExtensionHost::ConstructExtensionHostInitializationData::Fn(
		&Environment,
	)
	.await
	{
		Ok(InitData) => {
			let Directory =
				crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Resolve::Fn(
					&ApplicationHandle,
				)
				.unwrap_or_else(|_| std::env::temp_dir());

			M!(std::fs::create_dir_all(&Directory) |> Best_Effort(|Error| dev_log!(
					"cocoon",

					"warn: [CocoonManagement] failed to create init data \
					 directory {}: {}",
					Directory.display(),

					Error
				)));

			let File = Directory.join("CocoonInitData.json");

			// Compact JSON: Cocoon parses this file with `JSON.parse`, so
			// indentation is pure overhead on both sides (the pretty form was
			// ~886 KB / 22k lines for the bundled extension catalog; compact is
			// ~542 KB). The write goes through Tokio's filesystem driver so the
			// runtime worker is free while the bytes land on disk.
			let Written = match serde_json::to_vec(&InitData) {
				Ok(Bytes) => tokio::fs::write(&File, Bytes)
					.await
					.map_err(|Error| Error.to_string()),

				Err(Error) => Err(Error.to_string()),
			};

			match Written {
				Ok(()) => {
					CocoonEnvironment.insert(
						"LAND_INIT_DATA_FILE".into(),

						File.to_string_lossy().into_owned(),
					);

					dev_log!(
						"cocoon",

						"[CocoonManagement] wrote extension-host init data to {}",

						File.display()
					);
				},

				Err(Error) => {
					dev_log!(
						"cocoon",

						"warn: [CocoonManagement] failed to write extension-host \
						 init data: {}",
						Error
					);
				},
			}
		},

		Err(Error) => {
			dev_log!(
				"cocoon",

				"warn: [CocoonManagement] failed to construct extension-host \
				 init data: {:?}",
				Error
			);
		},
	}

	let mut Command =
		Hosted::Process::Specification::Specification::New(&ResolvedNodeBinary.Path);

	let mut Arguments: Vec<String> = Vec::new();

	// `--InspectExtensions` / `--InspectBreakExtensions` become Node's
	// `--inspect[=host:port]` / `--inspect-brk[=host:port]` argument in front
	// of the Cocoon bootstrap script, so the extension host publishes its
	// inspector on the requested port (and pauses when `Break` was asked).
	if let Some(Inspect) =
		crate::CLI::LaunchOverrides::Get().InspectExtensions.as_ref()
	{
		let Flag = match Inspect.Break {
			true => "--inspect-brk",

			false => "--inspect",
		};

		Arguments.push(format!("{Flag}=127.0.0.1:{}", Inspect.Port));
	}

	Arguments.push(ScriptPath.display().to_string());

	Command.Arguments = Arguments;

	Command.ClearEnvironment = true;

	Command.Environment = CocoonEnvironment.into_iter().collect();

	// Piped but idle stdin: Cocoon keeps the historical open pipe and the
	// runner holds the write end for the child's whole lifetime.
	Command.Stdin = Hosted::Process::Stdin::Stdin::Piped;

	Command.KillGrace = Duration::from_millis(500);

	let Log_Forwarder = Arc::new(std::sync::Mutex::new(
		super::ForwardCocoonLogs::LaunchForwardCocoonLogs::New(),
	));

	let Event_Sink: Hosted::Platform::Process::Supervisor::Supervisor_Event::Event_Sink = {
		let Log_Forwarder = Arc::clone(&Log_Forwarder);

		Arc::new(move |Event| {
			use Hosted::Platform::Process::Supervisor::Supervisor_Event::Supervisor_Event;

			use crate::{
				IPC::Common::HealthStatus::HealthIssue::HealthStatusHealthIssue as HealthIssue,
				ProcessManagement::CocoonManagement::State::CocoonHealth,
			};

			match Event {
				Supervisor_Event::Spawned { PID, Lease_Attached, .. } => {
					if Lease_Attached {
						dev_log!(
							"cocoon",
							"[CocoonManagement] Cocoon PID {} is owned by the \
							 shared process lease",
							PID
						);
					}

					dev_log!(
						"cocoon",
						"[CocoonManagement] Cocoon process spawned [PID: {}]",
						PID
					);

					dev_log!("cocoon", "spawned PID={}", PID);
				},

				Supervisor_Event::Lease_Failed { PID, Message, .. } => {
					dev_log!(
						"cocoon",
						"warn: [CocoonManagement] failed to attach a \
						 kill-on-close lease to Cocoon PID {}: {}; hard kill \
						 falls back to tree termination",
						PID,
						Message
					);
				},

				Supervisor_Event::Log(Record) => {
					Log_Forwarder
						.lock()
						.unwrap_or_else(|Poisoned| Poisoned.into_inner())
						.Fn(&Record);
				},

				Supervisor_Event::Exited { PID, ExitCode, Elapsed, .. } => {
					// The exited extension host owned every watched
					// shared-storage extension and every registered sync key;
					// drop them as soon as the exit is observed, before any
					// restart is scheduled.
					crate::Environment::Transport::StorageProvider::WatchExtensionStorage::Clear();

					crate::Environment::Transport::StorageProvider::Sync::ClearSyncKeys::Fn();

					crate::Environment::Runtime::TerminalProvider::Extensions::ClearExtHostTerminals::Fn();

					let Exit_Code = ExitCode.unwrap_or(-1);

					dev_log!(
						"cocoon",
						"warn: [CocoonHealth] Cocoon process crashed [PID: {}] \
						 [Exit Code: {}] [Uptime: {}s]",
						PID,
						Exit_Code,
						Elapsed.as_secs()
					);

					let mut Health = CocoonHealth::Const
						.lock()
						.unwrap_or_else(|Poisoned| Poisoned.into_inner());

					Health.AddIssue(HealthIssue::Custom(format!(
						"ProcessCrashed (Exit code: {})",
						Exit_Code
					)));

					dev_log!(
						"cocoon",
						"warn: [CocoonHealth] Health score: {}",
						Health.HealthScore
					);
				},

				Supervisor_Event::Restart_Scheduled {
					Attempt, Delay, ..
				} => {
					let BackoffSecs = Delay.as_secs();

					dev_log!(
						"cocoon",
						"[CocoonHealth] Scheduling restart attempt {} in {}s",
						Attempt,
						BackoffSecs
					);
				},

				Supervisor_Event::Restart_Refused { Reason, .. } => {
					use Hosted::Platform::Process::Supervisor::Restart_Policy::Restart_Refusal;

					match Reason {
						Restart_Refusal::Suppressed => {
							dev_log!(
								"cocoon",
								"[CocoonHealth] Restart suppressed for \
								 deliberate shutdown/close"
							);
						},

						Restart_Refusal::Exhausted => {
							dev_log!(
								"cocoon",

								"error: [CocoonHealth] Max restarts ({}) \
								 reached; not restarting",
								Hosted::Platform::Process::Supervisor::Runtime::Query::Snapshot::Fn(
									"cocoon",
								)
								.map(|Snapshot| Snapshot.Restart_Attempts)
								.unwrap_or(0)
							);
						},

						Restart_Refusal::Policy_Never => {},
					}
				},

				Supervisor_Event::Respawn_Started { Delay, .. } => {
					dev_log!(
						"cocoon",
						"[CocoonRestart] Restarting Cocoon after {}s backoff...",
						Delay.as_secs()
					);
				},

				Supervisor_Event::Respawn_Settled { Success, Message, .. } => {
					if Success {
						dev_log!(
							"cocoon",
							"[CocoonRestart] Cocoon restarted successfully"
						);
					} else {
						dev_log!(
							"cocoon",
							"error: [CocoonRestart] Restart failed: {}",
							Message
						);
					}
				},

				Supervisor_Event::Respawn_Skipped { Reason, .. } => {
					use Hosted::Platform::Process::Supervisor::Respawn::Respawn_Skip;

					match Reason {
						Respawn_Skip::Suppressed => dev_log!(
							"cocoon",
							"[CocoonRestart] Restart suppressed by shutdown/close; skipping respawn"
						),

						Respawn_Skip::Running => dev_log!(
							"cocoon",
							"[CocoonRestart] A Cocoon child is already running; skipping stale restart"
						),

						Respawn_Skip::In_Progress => dev_log!(
							"cocoon",
							"[CocoonRestart] Another restart is already launching; skipping stale restart"
						),
					}
				},

				Supervisor_Event::Stopped { .. } => {},

				Supervisor_Event::Failed { Message, .. } => {
					dev_log!(
						"cocoon",
						"warn: [CocoonHealth] Error checking process status: {}",
						Message
					);

					let mut Health = CocoonHealth::Const
						.lock()
						.unwrap_or_else(|Poisoned| Poisoned.into_inner());

					Health.AddIssue(HealthIssue::Custom(format!(
						"ProcessCheckError: {}",
						Message
					)));
				},

				_ => {},
			}
		})
	};

	let Specification =
		Hosted::Platform::Process::Supervisor::Child_Specification::ChildSpecification::New(
			"cocoon", Command,
		)
		.With_Shutdown_Order(20)
		.With_Lease_Grace(Duration::from_millis(500))
		.With_Restart(
			Hosted::Platform::Process::Supervisor::Restart_Policy::Restart_Policy::Backoff {
				Initial: Duration::from_secs(1),

				Maximum: Duration::from_secs(16),

				Maximum_Attempts:
					super::super::Contract::MaxRestartAttempts::Const,

				Quiet_Window: Duration::from_secs(
					super::super::Contract::RestartWindowSeconds::Const,
				),

				Reset_On_Start: true,
			},
		)
		.With_Respawn(Arc::new({
			let RespawnHandle = std::sync::Mutex::new(ApplicationHandle.clone());

			let RespawnEnvironment = Arc::clone(&Environment);

			move || -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), String>>>> {
				let Handle = RespawnHandle
					.lock()
					.unwrap_or_else(|Poisoned| Poisoned.into_inner())
					.clone();

				Box::pin(
					super::LaunchAndManageCocoonSideCar::Fn(
						Handle,

						RespawnEnvironment.clone(),
					)
					.map_err(|Error| Error.to_string()),
				)
			}
		}))
		.With_Event_Sink(Event_Sink);

	let Handle =
		match Hosted::Platform::Process::Supervisor::Runtime::Start::Fn(
			Specification,
		)
		.await
		{
			Ok(Handle) => Handle,

			Err(Error) => {
				return Err(Error_Common::ErrorCommon::IPCError {
					Description: format!(
						"Failed to spawn Cocoon with node={} (source={}): \
						 {}. Override with Pick=/absolute/path or install \
						 Node.js.",
						ResolvedNodeBinary.Path.display(),
						ResolvedNodeBinary.Source.AsLabel(),
						Error
					),
				});
			},
		};

	let ProcessID = Handle.PID().unwrap_or(0);

	// The sidecar hosts the vanilla VS Code extension host and drives its own
	// RPCProtocol handshake (Ready -> IExtensionHostInitData -> Initialized);
	// the Vine `cocoon-main` gRPC connect runs in a detached task below.
	dev_log!(
		"cocoon",
		"[CocoonManagement] vanilla extension host shim spawned for {}; \
		 self-handshaking over RPCProtocol",
		crate::Relay::Target::Const.to_string()
	);

	// Reset health monitor after a successful spawn
	{
		let mut Health = CocoonHealth::Const
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		Health.ClearIssues();

		dev_log!(
			"cocoon",
			"[CocoonManagement] Health monitor reset to active state"
		);
	}

	// Start background health monitoring. Exit detection, crash recording and
	// restart scheduling are owned by the supervisor actor and the event sink
	// installed above.
	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		crate::ProcessManagement::Sidecar::Health_Tick::Fn(
			crate::ProcessManagement::Sidecar::Kind::Kind::Cocoon,
		),
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	dev_log!(
		"cocoon",
		"[CocoonManagement] Background health monitoring started"
	);

	// Connect the Vine client under `cocoon-main` so `WaitForClientConnection`
	// in the IPC handlers can resolve once Cocoon's gRPC server binds the
	// loopback port. `ConnectToSideCar` owns the retry/backoff loop (30 s
	// budget); the detached task keeps the caller and the UI non-blocking.
	// A failure leaves Cocoon running in degraded mode, the same posture
	// AirStart takes for Air.
	let CocoonAddress = format!(
		"http://127.0.0.1:{}",
		super::super::Contract::CocoongRPCPort::Const
	);

	// Capture the configured telemetry level before the spawned connect task:
	// the ext host's `ExtHostTelemetry` starts at `TelemetryLevel.NONE` and
	// only learns the real level from `$initializeTelemetryLevel`. Sending it
	// once the gRPC connection is established avoids racing Cocoon boot.
	let TelemetryInit =
		crate::Environment::MountainEnvironment::EnvironmentProvider::Configuration::TelemetryInitPayload::Fn(&Environment);

	let LanguageEnvironment = Arc::clone(&Environment);

	let StatusBarEnvironment = Arc::clone(&Environment);

	Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
		match Vine::Client::Connection::ConnectToSideCar::Fn(
			"cocoon-main".to_string(),

			CocoonAddress.clone(),
		)
		.await
		{
			Ok(()) => {
				dev_log!(
					"cocoon",

					"[CocoonManagement] Cocoon gRPC connection established at {}",

					CocoonAddress
				);

				M!(Vine::Client::Dispatch::SendNotification::Fn(
					"cocoon-main".to_string(),

					"ExtHostTelemetry$initializeTelemetryLevel".to_string(),

					TelemetryInit.clone(),
				)
				.await |> Best_Effort(|Error| dev_log!(
					"cocoon",

					"warn: [CocoonManagement] telemetry level init failed: {:?}",

					Error
				)));

				// Like the language ids below, the level is resent across the
				// handshake window so a dropped early notification cannot leave
				// `ExtHostTelemetry` at `TelemetryLevel.NONE`.
				let RetryTelemetry = TelemetryInit;

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					for Delay in [500u64, 1_500, 3_000, 6_000] {
						tokio::time::sleep(tokio::time::Duration::from_millis(
							Delay,
						))
						.await;

						M!(Vine::Client::Dispatch::SendNotification::Fn(
							"cocoon-main".to_string(),

							"ExtHostTelemetry$initializeTelemetryLevel"
								.to_string(),

							RetryTelemetry.clone(),
						)
						.await |> Best_Effort(|Error| dev_log!(
							"cocoon",

							"warn: [CocoonManagement] telemetry level \
							 init retry failed: {:?}",
							Error
						)));
					}
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				// The gRPC listener accepts the connection before the vanilla
				// ext host handshake installs the reverse bridge, so an early
				// `$acceptLanguageIds` can be dropped. Resend across the
				// handshake window; accepting the same ids is idempotent.
				LanguageEnvironment.NotifyLanguageIDs().await;

				let RetryEnvironment = Arc::clone(&LanguageEnvironment);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					for Delay in [500u64, 1_500, 3_000, 6_000] {
						tokio::time::sleep(tokio::time::Duration::from_millis(
							Delay,
						))
						.await;

						RetryEnvironment.NotifyLanguageIDs().await;
					}
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				// The ext host's default terminal profile is normally pushed by
				// the workbench's
				// `MainThreadTerminalService._updateDefaultProfile`;
				// Land's workbench service is an ext-host shim with dead RPC,
				// so Mountain owns the push. Send the resolved profile at init
				// (and across the handshake window, idempotent because the ext
				// host only fires `env.onDidChangeShell` when the path
				// changes).
				let ProfileEnvironment = Arc::clone(&LanguageEnvironment);

				if !crate::Environment::TerminalProvider::Profiles::Launch::SendDefaultProfileAtInit::Fn(
					&ProfileEnvironment,
				)
				.await
				{
					dev_log!(
						"cocoon",

						"warn: [CocoonManagement] default terminal profile \
						 was not accepted at init"
					);
				}

				let RetryProfileEnvironment = Arc::clone(&ProfileEnvironment);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					for Delay in [500u64, 1_500, 3_000, 6_000] {
						tokio::time::sleep(tokio::time::Duration::from_millis(
							Delay,
						))
						.await;

						if !crate::Environment::TerminalProvider::Profiles::Launch::SendDefaultProfileAtInit::Fn(
							&RetryProfileEnvironment,
						)
						.await
						{
							dev_log!(
								"cocoon",

								"warn: [CocoonManagement] default terminal \
								 profile retry after {}ms was not accepted",
								Delay
							);
						}
					}
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				// The ext host's static status-bar map starts empty; upstream
				// `mainThreadStatusBar.ts` replays every existing entry once at
				// startup. Do the same here (and across the handshake window so
				// an early batch is not lost); the map is keyed by `entryID`,
				// so repeating the batch is idempotent.
				crate::Environment::StatusBarProvider::EntryManagement::ReplayStatusBarEntries::Fn(
					&StatusBarEnvironment,
				)
				.await;

				let RetryStatusBar = Arc::clone(&StatusBarEnvironment);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					for Delay in [500u64, 1_500, 3_000, 6_000] {
						tokio::time::sleep(tokio::time::Duration::from_millis(
							Delay,
						))
						.await;

						crate::Environment::StatusBarProvider::EntryManagement::ReplayStatusBarEntries::Fn(
							&RetryStatusBar,
						)
						.await;
					}
				}).expect("Hosted::Execution spawn requires a Tokio runtime");
			},

			Err(Error) => {
				dev_log!(
					"cocoon",

					"warn: [CocoonManagement] Cocoon spawned but gRPC connect failed ({}); \
					 workbench continues in degraded mode",
					Error
				);
			},
		}
	}).expect("Hosted::Execution spawn requires a Tokio runtime");

	Ok(())
}

use std::{sync::Arc, time::Duration};

use Common::Error::Common as Error_Common;
use tauri::AppHandle;

use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	ProcessManagement::{CocoonManagement::State::CocoonHealth, NodeResolver},
	dev_log,
};