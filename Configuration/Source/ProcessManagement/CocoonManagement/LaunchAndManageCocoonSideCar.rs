//! # LibraryMountain::ProcessManagement::CocoonManagement::LaunchAndManageCocoonSideCar: launch and wire Cocoon
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: AppHandle, Environment: Arc<MountainEnvironment>)
//!   -> Result<(), Error_Common::Enum>`: resolves the bundle, sweeps stale
//!   Cocoon processes, resolves Node, spawns the sidecar with the built
//!   environment and piped IO, forwards IO, stores process state, resets the
//!   health monitor, wires the restart handler and spawns the health monitor
//!   task.
//! - `MUST` store the spawned PID in `CocoonPID` and clear health issues after
//!   a successful spawn.
//! - `MUST` clear the extension file-system provider registry
//!   (`Environment::FileSystemProvider::Registry::Clear`) before spawning so a
//!   restarted or reloaded extension host starts with no stale scheme entries.
//! - Spawns a detached task that calls
//!   `Vine::Client::ConnectToSideCar::Fn("cocoon-main",
//!   "http://127.0.0.1:<CocoonGRPCPort>")`, letting the Vine client own the
//!   retry/backoff loop until Cocoon binds; a failure is logged as degraded
//!   via `dev_log`.
//! - Refuses a missing bundle with `FileSystemNotFound` and spawn failures with
//!   `IPCError` naming the resolved Node path and source (mechanism:
//!   `Result`/`map_err`).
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

use std::{process::Stdio, sync::Arc};

use Common::Error::Common as Error_Common;
use tauri::{AppHandle, Manager};
use tokio::process::Command;

use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	ProcessManagement::NodeResolver,
	dev_log,
};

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
	let ScriptPath = super::ResolveBootstrapScript::Fn(&ApplicationHandle)?;

	// A fresh extension host starts with no providers registered: drop every
	// scheme recorded by the previous Cocoon instance so a stale provider
	// handle is never called after a restart/reload.
	crate::Environment::FileSystemProvider::Registry::Clear();

	dev_log!(
		"cocoon",
		"[CocoonManagement] Cleared extension file-system provider registry \
		 for fresh Cocoon"
	);

	// Zombie-Cocoon sweep: a prior Mountain may have exited without killing
	// its child, leaving the stale node process holding the gRPC port. Probe
	// the port and terminate any listener before spawning a fresh Cocoon.
	super::SweepStaleCocoon::Fn(super::CocoonGRPCPort);

	// Resolve the Node binary via NodeResolver (shipped -> version managers
	// -> homebrew -> PATH). Overridable via `Pick=/absolute/path/to/node`.
	let ResolvedNodeBinary =
		NodeResolver::ResolveNodeBinary::Fn(&ApplicationHandle);

	let mut CocoonEnvironment = super::BuildCocoonEnvironment::Fn();

	// Hand the workspace folders, extensions and environment paths Mountain
	// already knows to Cocoon. Without this the extension host synthesizes an
	// empty workspace (`workspace: null`) and extensions such as `vscode.git`
	// boot with zero folders. A failure to construct or write the payload is
	// non-fatal: Cocoon then falls back to its own synthesized init data.
	match crate::ProcessManagement::InitializationData::ConstructExtensionHostInitializationData(
		&Environment,
	)
	.await
	{
		Ok(InitData) => {
			let Directory = ApplicationHandle
				.path()
				.app_data_dir()
				.unwrap_or_else(|_| std::env::temp_dir());

			let _ = std::fs::create_dir_all(&Directory);

			let File = Directory.join("CocoonInitData.json");

			let Written = serde_json::to_vec_pretty(&InitData)
				.map_err(|Error| Error.to_string())
				.and_then(|Bytes| {
					std::fs::write(&File, Bytes)
						.map_err(|Error| Error.to_string())
				});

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

	let mut NodeCommand = Command::new(&ResolvedNodeBinary.Path);

	NodeCommand
		.arg(&ScriptPath)
		.env_clear()
		.envs(CocoonEnvironment)
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped());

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

	super::CocoonPID.store(ProcessID, std::sync::atomic::Ordering::Relaxed);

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
		crate::Relay::TARGET.to_string()
	);

	// Store process handle for health monitoring and management
	{
		let mut state = super::CocoonState.lock().await;

		state.ChildProcess = Some(ChildProcess);

		state.IsRunning = true;

		state.StartTime = Some(tokio::time::Instant::now());

		dev_log!("cocoon", "[CocoonManagement] Process state updated: Running");
	}

	// Reset health monitor after a successful spawn
	{
		let mut health = super::CocoonHealth.lock().await;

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

	tokio::spawn(super::MonitorCocoonHealthTask::Fn(Arc::clone(
		&super::CocoonState,
	)));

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
	let CocoonAddress = format!("http://127.0.0.1:{}", super::CocoonGRPCPort);

	tokio::spawn(async move {
		match crate::Vine::Client::ConnectToSideCar::Fn(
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
