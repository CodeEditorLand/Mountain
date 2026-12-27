//! # LibraryMountain::ProcessManagement::ServerManagement::Lifecycle::Fn: launch server
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle) -> Result<String, Error_Common::Enum>`: launches
//!   the vanilla Node server for the `Workbench=Server` route and returns its
//!   URL once healthy.
//!
//! ## Limits
//!
//! - Returns `FileSystemNotFound` for a missing `serve.js`, and `IPCError` for
//!   a spawn failure, data-dir failure or health timeout.

/// Launches the vanilla Node server for the `Workbench=Server` route and
/// returns its URL once healthy.
///
/// # Errors
///
/// Returns `FileSystemNotFound` for a missing `serve.js`, and `IPCError` for a
/// spawn failure, data-dir failure or health timeout.
pub(crate) async fn Fn(
	ApplicationHandle:&AppHandle,
) -> Result<String, Error_Common::Enum> {
	let ScriptPath = ResolveServeScript::Fn(ApplicationHandle)?;

	let ScriptDir = ScriptPath
		.parent()
		.map(Path::to_path_buf)
		.unwrap_or_else(|| PathBuf::from("."));

	let ResolvedNodeBinary =
		NodeResolver::Resolve::ResolveNodeBinary::Fn::Fn(ApplicationHandle);

	let Port = Port::Fn();

	let DataDir = DataDir::Fn(ApplicationHandle);

	std::fs::create_dir_all(&DataDir).map_err(|Error| {
		Error_Common::Enum::IPCError {
			Description:format!(
				"Failed to create server data dir {}: {}",
				DataDir.display(),
				Error
			),
		}
	})?;

	let ServerArgs = Args::Fn(Port, &DataDir);

	let mut NodeCommand = crate::ProcessManagement::HiddenCommand::Tokio(
		&ResolvedNodeBinary.Path,
	);

	NodeCommand
		.arg(&ScriptPath)
		.args(&ServerArgs)
		.current_dir(&ScriptDir)
		.stdin(Stdio::null())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped());

	let mut ChildProcess = NodeCommand.spawn().map_err(|Error| {
		Error_Common::Enum::IPCError {
			Description:format!(
				"Failed to spawn vanilla server with node={} (source={}): {}. \
				 Override with Pick=/absolute/path or install Node.js.",
				ResolvedNodeBinary.Path.display(),
				ResolvedNodeBinary.Source.AsLabel(),
				Error
			),
		}
	})?;

	let PID = ChildProcess.id();

	ForwardIO::Fn(&mut ChildProcess);

	let ServerURL = URL::Fn(Port);

	{
		let mut State = match SharedState::Const.lock() {
			Ok(Guard) => Guard,

			Err(Poisoned) => Poisoned.into_inner(),
		};

		State.Child = Some(ChildProcess);

		State.PID = PID;

		State.URL = Some(ServerURL.clone());
	}

	dev_log!(
		"lifecycle",
		"[ServerManagement] Spawned vanilla server pid={:?} port={} url={}",
		PID,
		Port,
		ServerURL
	);

	if let Err(Cause) = WaitHealthy::Fn(
		&ServerURL,
		Duration::from_secs(HealthTimeoutSeconds::Const),
	)
	.await
	{
		Stop::Fn();

		return Err(Error_Common::Enum::IPCError {
			Description:format!(
				"Vanilla server failed health check: {}",
				Cause
			),
		});
	}

	dev_log!(
		"lifecycle",
		"[ServerManagement] Vanilla server healthy at {}",
		ServerURL
	);

	Ok(ServerURL)
}

use std::{
	path::{Path, PathBuf},
	process::Stdio,
	time::Duration,
};

use Common::Error::Common as Error_Common;
use tauri::AppHandle;
use tokio::process::Command;

use crate::{
	ProcessManagement::{
		NodeResolver,
		ServerManagement::{
			Discovery::ResolveServeScript,
			Endpoint::{Args, DataDir, Port, URL},
			Health::{HealthTimeoutSeconds, WaitHealthy},
			Lifecycle::{ForwardIO, SharedState, Stop},
		},
	},
	dev_log,
};
