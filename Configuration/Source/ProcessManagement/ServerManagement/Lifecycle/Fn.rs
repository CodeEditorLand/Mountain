//! # LibraryMountain::ProcessManagement::ServerManagement::Lifecycle::Fn: launch server
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle) -> Result<String, Error_Common::Enum>`: launches
//!   the vanilla Node server for the `Workbench=Server` route through the
//!   shared `Hosted::Platform::Process::Supervisor` with a declarative
//!   `ChildSpecification` named `"server"` (owned lease, shutdown order 30,
//!   HTTP readiness probe over the server URL with the configured interval and
//!   timeout, `Restart_Policy::Never`, correlated `[Server stdout]` / `[Server
//!   stderr]` log sink) and returns its URL once healthy.
//! - The readiness probe is the supervisor's declarative HTTP probe
//!   (`Readiness_Probe::HTTP`, one GET per interval bounded by a 1 s request
//!   timeout, accepting 2xx/3xx). A probe timeout stops the child through the
//!   supervisor and refuses with `IPCError` naming the timeout, URL and last
//!   probe error.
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
	ApplicationHandle: &AppHandle,
) -> Result<String, Error_Common::ErrorCommon> {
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
		Error_Common::ErrorCommon::IPCError {
			Description: format!(
				"Failed to create server data dir {}: {}",
				DataDir.display(),
				Error
			),
		}
	})?;

	let ServerArgs = Args::Fn(Port, &DataDir);

	let ServerURL = URL::Fn(Port);

	let mut Arguments = vec![ScriptPath.display().to_string()];

	Arguments.extend(ServerArgs.iter().cloned());

	let mut Command =
		Hosted::Process::Specification::Specification::New(&ResolvedNodeBinary.Path);

	Command.Arguments = Arguments;

	Command.WorkingDirectory = Some(ScriptDir);

	Command.Stdin = Hosted::Process::Stdin::Stdin::Null;

	Command.KillGrace = Duration::from_millis(500);

	let Specification =
		Hosted::Platform::Process::Supervisor::Child_Specification::ChildSpecification::New(
			"server", Command,
		)
		.With_Shutdown_Order(30)
		.With_Lease_Grace(Duration::from_millis(500))
		.With_Readiness(
			Hosted::Platform::Process::Supervisor::Readiness_Probe::Readiness_Probe::HTTP {
				URL: ServerURL.clone(),

				Interval: Duration::from_millis(
					HealthIntervalMilliseconds::Const,
				),

				Timeout: Duration::from_secs(HealthTimeoutSeconds::Const),

				Request_Timeout: Duration::from_millis(1000),
			},
		)
		.With_Event_Sink(Arc::new(|Event| {
			use Hosted::Platform::Process::Supervisor::Supervisor_Event::Supervisor_Event;

			match Event {
				Supervisor_Event::Log(Record) => {
					dev_log!(
						"server",
						"[Server {}] {}",
						Record.Stream.Label(),
						Record.Line
					);
				},

				Supervisor_Event::Lease_Failed { PID, Message, .. } => {
					dev_log!(
						"lifecycle",
						"warn: [ServerManagement] failed to attach a \
						 kill-on-close lease to vanilla server PID {}: {}",
						PID,
						Message
					);
				},

				Supervisor_Event::Readiness_Failed { Last_Error, .. } => {
					dev_log!(
						"lifecycle",
						"warn: [ServerManagement] vanilla server readiness \
						 failed: {}",
						Last_Error
					);
				},

				Supervisor_Event::Exited { Status, ExitCode, .. } => {
					dev_log!(
						"lifecycle",
						"[ServerManagement] Vanilla server exited \
						 (status={:?}, code={:?})",
						Status,
						ExitCode
					);
				},

				Supervisor_Event::Failed { Message, .. } => {
					dev_log!(
						"lifecycle",
						"warn: [ServerManagement] vanilla server wait error: {}",
						Message
					);
				},

				_ => {},
			}
		}));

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
						"Failed to spawn vanilla server with node={} \
						 (source={}): {}. Override with Pick=/absolute/path \
						 or install Node.js.",
						ResolvedNodeBinary.Path.display(),
						ResolvedNodeBinary.Source.AsLabel(),
						Error
					),
				});
			},
		};

	let PID = Handle.PID();

	{
		let mut State = match SharedState::Const.lock() {
			Ok(Guard) => Guard,

			Err(Poisoned) => Poisoned.into_inner(),
		};

		State.Supervisor = Some(Handle.clone());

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

	if let Err(Failure) = Handle.Wait_Ready().await {
		Stop::Fn();

		return Err(Error_Common::ErrorCommon::IPCError {
			Description: format!(
				"Vanilla server failed health check: server health timeout \
				 after {}s at {} ({})",
				Failure.Timeout.as_secs(),
				ServerURL,
				Failure.Last_Error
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
	sync::Arc,
	time::Duration,
};

use Common::Error::Common as Error_Common;
use tauri::AppHandle;

use crate::{
	ProcessManagement::{
		NodeResolver,
		ServerManagement::{
			Discovery::ResolveServeScript,
			Endpoint::{Args, DataDir, Port, URL},
			Health::{HealthIntervalMilliseconds, HealthTimeoutSeconds},
			Lifecycle::{SharedState, Stop},
		},
	},
	dev_log,
};
