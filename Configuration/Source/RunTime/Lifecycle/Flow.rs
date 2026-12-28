//! # LibraryMountain::RunTime::Lifecycle::Flow: the reload and restart flows owned by the lifecycle machine
//!
//! ## Contract
//!
//! - `Flow` enumerates the five product reload/restart flows: `Window_Reload`,
//!   `Extension_Host_Restart`, `Debug_Service_Reload`, `Update_Restart` and
//!   `Workspace_Reload`.
//! - `Flow::Phases(&self) -> &'static [Phase]` is the authored plan for a flow:
//!   a strictly ordered subsequence of `Phase::ALL`. A flow never skips or
//!   reorders a phase at runtime.
//! - `Flow::Label(&self) -> &'static str` is the stable wire label used in
//!   lifecycle logs and records.
//!
//! ## Limits
//!
//! - Plans are static product policy; a flow cannot add a phase at runtime.
//! - `Debug_Service_Reload` omits `Release_Session_Scope` because its start
//!   owner (`LaunchAndManageCocoonSideCar`) releases the extension-host session
//!   before spawning the next generation; releasing after the new host is
//!   visible would erase fresh state.
//! - `Update_Restart` omits `Readiness` and `Restore` because `Start` exits the
//!   process and the next boot owns them.

/// The five reload/restart flows that share the ordered lifecycle phases.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Flow {

	/// Reload the renderer webview (`workbench.action.reloadWindow`).
	Window_Reload,

	/// Restart the Cocoon extension host (`extensionHostStarter:kill`).
	Extension_Host_Restart,

	/// Reload the extension host through the debug-service wire
	/// (`extensionhostdebugservice:reload`).
	Debug_Service_Reload,

	/// Restart the whole application after an update (`nativeHost:relaunch`).
	Update_Restart,

	/// Switch the active workspace (`.code-workspace` enter).
	Workspace_Reload,
}

impl Flow {

	/// Every flow in stable declaration order.
	pub const ALL:[Flow; 5] = [
		Self::Window_Reload,

		Self::Extension_Host_Restart,

		Self::Debug_Service_Reload,

		Self::Update_Restart,

		Self::Workspace_Reload,
	];

	/// Stable lowercase label used in lifecycle logs and records.
	pub const fn Label(&self) -> &'static str {
		match self {
			Self::Window_Reload => "window-reload",

			Self::Extension_Host_Restart => "extension-host-restart",

			Self::Debug_Service_Reload => "debug-service-reload",

			Self::Update_Restart => "update-restart",

			Self::Workspace_Reload => "workspace-reload",
		}
	}

	/// Ordered phases executed by this flow.
	pub const fn Phases(&self) -> &'static [Phase] {
		match self {
			Self::Window_Reload => {
				&[
					Phase::Quiesce,

					Phase::Save_Persistence,

					Phase::Start,

					Phase::Restore,
				]
			},

			Self::Extension_Host_Restart => {
				&[
					Phase::Quiesce,

					Phase::Save_Persistence,

					Phase::Stop_Process_Supervisor,

					Phase::Release_Session_Scope,

					Phase::Start,

					Phase::Readiness,

					Phase::Restore,
				]
			},

			Self::Debug_Service_Reload => {
				&[
					Phase::Quiesce,

					Phase::Save_Persistence,

					Phase::Stop_Process_Supervisor,

					Phase::Start,

					Phase::Readiness,

					Phase::Restore,
				]
			},

			Self::Update_Restart => {
				&[
					Phase::Quiesce,

					Phase::Save_Persistence,

					Phase::Stop_Process_Supervisor,

					Phase::Release_Session_Scope,

					Phase::Start,
				]
			},

			Self::Workspace_Reload => {
				&[
					Phase::Quiesce,

					Phase::Save_Persistence,

					Phase::Start,

					Phase::Restore,
				]
			},
		}
	}
}

use super::Phase;
