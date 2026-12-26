//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Execution::KillProcess: local process killer
//!
//! ## Contract
//!
//! - `Fn(u32)`: kills a Mountain-spawned process by pid, best-effort (`taskkill
//!   /T /F` on Windows, `kill -TERM` elsewhere).
//!
//! ## Limits
//!
//! - Ignores kill failures; does not verify the process exited.

/// Kills a Mountain-spawned process by pid, best-effort.
pub(super) async fn Fn(PID:u32) {

	let PidText = PID.to_string();

	#[cfg(windows)]
	{
		let _ = crate::ProcessManagement::HiddenCommand::Tokio("taskkill")
			.args(["/PID", PidText.as_str(), "/T", "/F"])
			.status()
			.await;
	}

	#[cfg(not(windows))]
	{
		let _ = crate::ProcessManagement::HiddenCommand::Tokio("kill")
			.args(["-TERM", PidText.as_str()])
			.status()
			.await;
	}
}
