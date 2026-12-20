//! # Mountain::ProcessManagement::CocoonManagement::LaunchAndManageCocoonSideCar: launch and wire Cocoon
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
//! - Refuses a missing bundle with `FileSystemNotFound` and spawn failures with
//!   `IPCError` naming the resolved Node path and source (mechanism:
//!   `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Does not connect gRPC or send the legacy init handshake; the sidecar
//!   self-handshakes over RPCProtocol.
//! - Does not await the health monitor task or guarantee restarts on failure;
//!   the restart handler owns respawn.

use std::{process::Stdio, sync::Arc};

use Common::Error::Common as Error_Common;
use tauri::AppHandle;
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
	let SideCarIdentifier = super::CocoonSideCarIdentifier.to_string();

	let ScriptPath = super::ResolveBootstrapScript::Fn(&ApplicationHandle)?;

	// Zombie-Cocoon sweep: a prior Mountain may have exited without killing
	// its child, leaving the stale node process holding the gRPC port. Probe
	// the port and terminate any listener before spawning a fresh Cocoon.
	super::SweepStaleCocoon::Fn(super::CocoonGRPCPort);

	// Resolve the Node binary via NodeResolver (shipped -> version managers
	// -> homebrew -> PATH). Overridable via `Pick=/absolute/path/to/node`.
	let ResolvedNodeBinary =
		NodeResolver::ResolveNodeBinary::Fn(&ApplicationHandle);

	let mut NodeCommand = Command::new(&ResolvedNodeBinary.Path);

	NodeCommand
		.arg(&ScriptPath)
		.env_clear()
		.envs(super::BuildCocoonEnvironment::Fn())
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
	// no gRPC connect/init/activation burst runs here.
	dev_log!(
		"cocoon",
		"[CocoonManagement] vanilla extension host shim spawned for {}; \
		 self-handshaking over RPCProtocol",
		SideCarIdentifier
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
	let state_clone = Arc::clone(&super::CocoonState);

	tokio::spawn(super::MonitorCocoonHealthTask::Fn(state_clone));

	dev_log!(
		"cocoon",
		"[CocoonManagement] Background health monitoring started"
	);

	Ok(())
}
