//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Lifecycle::DisposeTerminal: removes the terminal from state and drops its PTY handle

/// Removes the terminal from state and drops its PTY handle.
///
/// Unknown ids return `Ok(())`.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	TerminalID: u64,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"terminal",
		"[TerminalProvider] Disposing terminal ID: {}",
		TerminalID
	);

	if RemoveExtensionTerminal(TerminalID) {
		let IPCProvider: Arc<dyn IPC::Provider::IPCProviderTrait> =
			Environment.Require();

		SendCocoonNotification(
			&IPCProvider,
			"$acceptProcessShutdown",
			json!([TerminalID, true]),
		)
		.await;

		SendCocoonNotification(
			&IPCProvider,
			"$acceptTerminalClosed",
			json!({ "id": TerminalID }),
		)
		.await;

		SendCocoonNotification(
			&IPCProvider,
			"$closeTerminal",
			json!([TerminalID]),
		)
		.await;

		return Ok(());
	}

	#[cfg(not(feature = "ReactorTerminalState"))]
	let TerminalArc = Environment
		.ApplicationState
		.Feature
		.Terminals
		.with_active_mut(|Map| Map.remove(&TerminalID));

	#[cfg(feature = "ReactorTerminalState")]
	let TerminalArc =
		Environment.ApplicationState.Feature.Terminals.Remove(TerminalID).await;

	match TerminalArc {
		Some(TerminalArc) => {
			#[cfg(not(feature = "ReactorTerminalState"))]
			let (ProcessKiller, ProcessID) = {
				let Guard = TerminalArc.lock();

				(Guard.ProcessKiller.clone(), Guard.OSProcessIdentifier)
			};

			#[cfg(feature = "ReactorTerminalState")]
			let (ProcessKiller, ProcessID) = (
				TerminalArc.ProcessKiller.clone(),
				TerminalArc.OSProcessIdentifier,
			);

			// On Windows dropping the ConPTY master does not reliably
			// terminate the shell process; terminate the process tree
			// through the shared Hosted::Platform::Process owner (no
			// taskkill child, no console window), then use portable-pty's
			// killer handle as the fallback for every platform.
			#[cfg(target_os = "windows")]
			if let Some(PID) = ProcessID {
				let Grace =
					Hosted::Process::Specification::Specification::New("").KillGrace;

				let _ =
					Hosted::Platform::Process::Native::Terminate_Tree::Fn(
						PID, Grace,
					);
			}

			if let Some(Killer) = ProcessKiller {
				let _ = Killer.lock().kill();
			}

			// Dropping the PTY master's writer and reader handles closes
			// the pty after the shell has been terminated.
			drop(TerminalArc);
		},

		None => {},
	}

	Ok(())
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
};
use serde_json::json;

use crate::Environment::MountainEnvironment::MountainEnvironment;
use crate::Environment::Runtime::TerminalProvider::Extensions::RemoveExtensionTerminal::Fn as RemoveExtensionTerminal;
use crate::Environment::Runtime::TerminalProvider::Profiles::Default::SendCocoonNotification::Fn as SendCocoonNotification;
use crate::dev_log;
