//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch::LaunchAndManageCocoonSideCar: launch and wire Cocoon
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: AppHandle, Environment: Arc<MountainEnvironment>)
//!   -> Result<(), Error_Common::Enum>`: resolves the bundle, sweeps stale
//!   Cocoon processes against the resolved Node image and bootstrap script
//!   through `Hosted::Platform::Process::Sweep_Listener`, spawns the sidecar
//!   with the built environment and piped IO, attaches it to an owned
//!   kill-on-close process lease retained in the named registry under
//!   `"cocoon"`, forwards IO, stores process state, resets the health monitor,
//!   wires the restart handler and spawns the health monitor task.
//! - `MUST` install the shared exit hook before spawning so a later panic or
//!   exit releases every owned lease, and `MUST` attach the lease immediately
//!   after spawn (before any IO forwarding or await) so descendants created by
//!   the sidecar stay inside the Windows job object; a failed attachment is
//!   logged and the hard-kill tree fallback still applies.
//! - `MUST` store the spawned PID in `CocoonPID` and clear health issues after
//!   a successful spawn.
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
//!   the restart handler owns respawn.

/// Launches the Cocoon sidecar, forwards its IO and starts health monitoring
/// and restart wiring.
///
/// # Errors
///
/// Returns `FileSystemNotFound` when the bootstrap bundle is missing and
/// `IPCError` when the Node process cannot be spawned.
pub(crate) async fn Fn(
	ApplicationHandle:AppHandle,

	Environment:Arc<MountainEnvironment>,
) -> Result<(), Error_Common::Enum> {
	Hosted::Platform::Process::Install_Exit_Hook();

	let ScriptPath = super::ResolveBootstrapScript::Fn(&ApplicationHandle)?;

	// A fresh extension host starts with no providers registered: drop every
	// scheme recorded by the previous Cocoon instance so a stale provider
	// handle is never called after a restart/reload.
	crate::Environment::FileSystemProvider::Registry::Lookup::Clear::Fn();

	// The reserved subscription registry is scoped to one extension host: drop
	// every listener handle recorded by the previous Cocoon instance. The
	// registry is bookkeeping only and does not deliver events.
	crate::Environment::MountainEnvironment::SubscriptionProvider::ClearAll::Fn(
	);

	// A fresh extension host has not watched any shared extension storage and
	// has not registered any sync keys yet: drop the previous session's entries
	// so stale ids cannot over-notify or leak into sync payloads.
	crate::Environment::Transport::StorageProvider::WatchExtensionStorage::Clear();

	crate::Environment::Transport::StorageProvider::Sync::ClearSyncKeys::Fn();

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

	let mut CocoonEnvironment =
		super::BuildCocoonEnvironment::Fn(&ApplicationHandle);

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

	let mut NodeCommand = crate::ProcessManagement::HiddenCommand::Tokio(
		&ResolvedNodeBinary.Path,
	);

	NodeCommand
		.arg(&ScriptPath)
		.env_clear()
		.envs(CocoonEnvironment)
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped());

	// Own process group on Unix so the shared process lease can terminate the
	// sidecar's whole descendant tree, not only the direct node process.
	#[cfg(unix)]
	NodeCommand.process_group(0);

	let mut ChildProcess = NodeCommand.spawn().map_err(|Error| {
		Error_Common::Enum::IPCError {
			Description:format!(
				"Failed to spawn Cocoon with node={} (source={}): {}. \
				 Override with Pick=/absolute/path or install Node.js.",
				ResolvedNodeBinary.Path.display(),
				ResolvedNodeBinary.Source.AsLabel(),
				Error
			),
		}
	})?;

	let ProcessID = ChildProcess.id().unwrap_or(0);

	// Retain a kill-on-close process lease before forwarding IO: on Windows
	// the job object owns node and every descendant it creates (PTY replay
	// generators, powershell helpers); closing the job handle on release,
	// panic or Mountain exit terminates the whole tree. On Unix the lease
	// terminates the sidecar's process group.
	match Hosted::Platform::Process::Lease::Attach(
		ProcessID,
		Hosted::Platform::Process::Policy::Owned,
		std::time::Duration::from_millis(500),
	) {
		Ok(Cocoon_Lease) => {
			let _ = Hosted::Platform::Process::Registry::Hold(
				"cocoon",
				Cocoon_Lease,
			);

			dev_log!(
				"cocoon",
				"[CocoonManagement] Cocoon PID {} is owned by the shared \
				 process lease",
				ProcessID
			);
		},

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonManagement] failed to attach a kill-on-close \
				 lease to Cocoon PID {}: {}; hard kill falls back to tree \
				 termination",
				ProcessID,
				Error
			);
		},
	}

	super::super::State::CocoonPID::Const
		.store(ProcessID, std::sync::atomic::Ordering::Relaxed);

	dev_log!(
		"cocoon",
		"[CocoonManagement] Cocoon process spawned [PID: {}]",
		ProcessID
	);

	dev_log!("cocoon", "spawned PID={}", ProcessID);

	super::SpawnCocoonIOForwarders::Fn(&mut ChildProcess);

	// The sidecar hosts the vanilla VS Code extension host and drives its own
	// RPCProtocol handshake (Ready -> IExtensionHostInitData -> Initialized);
	// the Vine `cocoon-main` gRPC connect runs in a detached task below.
	dev_log!(
		"cocoon",
		"[CocoonManagement] vanilla extension host shim spawned for {}; \
		 self-handshaking over RPCProtocol",
		crate::Relay::Target::Const.to_string()
	);

	// Store process handle for health monitoring and management
	{
		let mut state = super::super::State::CocoonState::Const.lock().await;

		state.ChildProcess = Some(ChildProcess);

		// A fresh launch clears any reload-only force request consumed by this
		// spawn. `RestartSuppressed` is intentionally not cleared here: a
		// shutdown/close that began while this launch was in flight must stay
		// suppressed, and intentional launches clear it in `InitializeCocoon`
		// or `PrepareReloadRestart`.
		state.ForceRestart = false;

		state.IsRunning = true;

		state.RestartInProgress = false;

		state.StartTime = Some(tokio::time::Instant::now());

		dev_log!("cocoon", "[CocoonManagement] Process state updated: Running");
	}

	// Reset health monitor after a successful spawn
	{
		let mut health = super::super::State::CocoonHealth::Const.lock().await;

		health.ClearIssues();

		dev_log!(
			"cocoon",
			"[CocoonManagement] Health monitor reset to active state"
		);
	}

	// Wire up the automatic-restart channel. The health monitor sends a
	// backoff duration (in seconds) on crash; the handler task sleeps then
	// calls LaunchAndManageCocoonSideCar to respawn Cocoon.
	super::SpawnRestartHandler::Fn(&ApplicationHandle, &Environment).await;

	// Start background health monitoring

	tokio::spawn(super::super::Health::MonitorCocoonHealthTask::Fn::Fn(
		Arc::clone(&super::super::State::CocoonState::Const),
	));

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

	tokio::spawn(async move {
		match crate::Vine::Client::Connection::ConnectToSideCar::Fn(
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

				M!(crate::Vine::Client::Dispatch::SendNotification::Fn(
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

				tokio::spawn(async move {
					for Delay in [500u64, 1_500, 3_000, 6_000] {
						tokio::time::sleep(tokio::time::Duration::from_millis(
							Delay,
						))
						.await;

						M!(crate::Vine::Client::Dispatch::SendNotification::Fn(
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
				});

				// The gRPC listener accepts the connection before the vanilla
				// ext host handshake installs the reverse bridge, so an early
				// `$acceptLanguageIds` can be dropped. Resend across the
				// handshake window; accepting the same ids is idempotent.
				LanguageEnvironment.NotifyLanguageIDs().await;

				let RetryEnvironment = Arc::clone(&LanguageEnvironment);

				tokio::spawn(async move {
					for Delay in [500u64, 1_500, 3_000, 6_000] {
						tokio::time::sleep(tokio::time::Duration::from_millis(
							Delay,
						))
						.await;

						RetryEnvironment.NotifyLanguageIDs().await;
					}
				});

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

				tokio::spawn(async move {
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
				});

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

				tokio::spawn(async move {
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
				});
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
	});

	Ok(())
}

use std::{process::Stdio, sync::Arc};

use Common::Error::Common as Error_Common;
use tauri::{AppHandle, Manager};
use tokio::process::Command;

use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	ProcessManagement::NodeResolver,
	dev_log,
};
