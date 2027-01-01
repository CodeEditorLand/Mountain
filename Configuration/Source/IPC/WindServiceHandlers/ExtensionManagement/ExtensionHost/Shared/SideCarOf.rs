//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::Shared::SideCarOf: debug session sidecar lookup

/// Resolves the sidecar that hosts `SessionID`, falling back to `cocoon-main`.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost) fn Fn(
	RunTime:&ApplicationRunTime,

	SessionID:&str,
) -> String {

	if SessionID.is_empty() {
		return DefaultSideCar::Const.to_string();
	}

	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Debug
		.GetDebugSession(SessionID)
		.map(|Session| Session.Body.SideCarIdentifier)
		.filter(|SideCar| !SideCar.is_empty())
		.unwrap_or_else(|| DefaultSideCar::Const.to_string())
}

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

use super::DefaultSideCar;
