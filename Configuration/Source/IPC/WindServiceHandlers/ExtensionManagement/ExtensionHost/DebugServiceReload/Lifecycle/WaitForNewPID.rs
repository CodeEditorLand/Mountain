//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::DebugServiceReload::Lifecycle::WaitForNewPID: wait for a new Cocoon PID

/// Waits for `GetCocoonPID` to report a PID different from `OldPID`.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::DebugService::DebugServiceReload) async fn Fn(
	OldPID: u32,

	BudgetMilliseconds: u64,
) -> Option<u32> {
	let Clock = Hosted::Time::System_Clock::System_Clock::New();

	let Deadline = Clock
		.Uptime()
		.saturating_add(Duration::from_millis(BudgetMilliseconds));

	loop {
		let _ = PollCocoonExit().await;

		if let Some(PID) = GetCocoonPID() {
			if PID != OldPID {
				return Some(PID);
			}
		}

		if Clock.Uptime() >= Deadline {
			return None;
		}

		tokio::time::sleep(Duration::from_millis(
			super::super::Contract::ReattachPollMilliseconds::Const,
		))
		.await;
	}
}

use std::time::Duration;

use crate::ProcessManagement::CocoonManagement::{
	Lifecycle::PollCocoonExit::Fn as PollCocoonExit,
	State::GetCocoonPID::Fn as GetCocoonPID,
};
