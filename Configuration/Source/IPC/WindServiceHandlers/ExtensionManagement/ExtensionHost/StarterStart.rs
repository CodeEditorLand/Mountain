//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::StarterStart: `extensionHostStarter:start` handler
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <RunTime>, <Arguments>) -> Result<Value, String>`:
//!   ensures the Cocoon extension host process runs and answers `{ "pid":
//!   <pid> }`. When no Cocoon PID exists it launches the sidecar through the
//!   canonical `ProcessManagement::CocoonManagement::Lifecycle::Control::
//!   InitializeCocoon::Fn` owner (which spawns the Node sidecar through the
//!   shared `Hosted::Platform::Process::Supervisor`); an existing PID is
//!   reported unchanged and nothing is spawned twice.
//! - `MUST` report the Cocoon PID and never substitute Mountain's own PID for
//!   an absent host: `pid` is `null` when the launch is gated off
//!   (`Spawn=false` or the `ExtensionHostCocoon` feature off) or the spawn
//!   produced no PID (upstream's `pid: undefined`).
//! - Refuses a failed launch with `"extensionHostStarter:start: Cocoon did not
//!   launch: <cause>"`; the cause is the `InitializeCocoon` error.
//! - `MUST` keep the host id and the workbench's `opts` (`env`, `execArgv`,
//!   response channel/nonce) diagnostic only: Land relays the renderer's
//!   extension-host port through Wind's `ipcMessagePort.acquire` bridge into
//!   the one Cocoon host, so no second Node process is spawned for `opts`.
//!
//! ## Limits
//!
//! - `InitializeCocoon` is not single-flight: a launch already in progress
//!   when a start arrives can spawn a second sidecar; each launch sweeps stale
//!   Cocoon processes first and the Cocoon health monitor/supervisor own
//!   recovery.
//! - Does not await Cocoon readiness; the renderer's handshake is served by
//!   Wind's port bridge and the sidecar's own RPC connection is owned by the
//!   launch/health tasks.
//! - Ignores unknown argument shapes; a missing host id is logged as `-`.

/// Ensures the Cocoon extension host runs and reports its PID.
///
/// # Errors
///
/// Returns an error string when `InitializeCocoon` fails to launch the host.
pub async fn Fn(
	ApplicationHandle:tauri::AppHandle,

	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let HostID = ArgString(&Arguments, 0);

	let mut Launched = false;

	if GetCocoonPID().is_none() {
		Launched = true;

		crate::ProcessManagement::CocoonManagement::Lifecycle::Control::InitializeCocoon::Fn(
			&ApplicationHandle,

			&RunTime.Environment,
		)
		.await
		.map_err(|Error| {
			format!("extensionHostStarter:start: Cocoon did not launch: {Error}")
		})?;
	}

	let PID = GetCocoonPID();

	dev_log!(
		"exthost",

		"extensionHostStarter:start host={} launched={} pid={:?}",

		match HostID.is_empty() {
			true => "-",

			false => HostID.as_str(),
		},

		Launched,

		PID
	);

	Ok(json!({ "pid": PID }))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	ProcessManagement::CocoonManagement::State::GetCocoonPID::Fn as GetCocoonPID,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
