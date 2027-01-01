//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::TerminalProcessDetails: build `IProcessDetails`
//!
//! ## Contract
//!
//! - `Fn(<TerminalState>, <IsOrphan>, <WorkspaceID>, <WorkspaceName>) ->
//!   Value`: builds the `IProcessDetails` object VS Code's `localPty` backend
//!   consumes for layout restore, session attach and persisted terminal state.
//! - Uses the live terminal's pid, cwd, title, shell integration nonce and
//!   restored-from id; never invents a pid.

/// Builds the VS Code `IProcessDetails` object for one active terminal.
pub(crate) fn Fn(
	Terminal: &TerminalStateDTO,

	IsOrphan: bool,

	WorkspaceID: &str,

	WorkspaceName: &str,
) -> Value {
	let Title = if Terminal.Title.is_empty() {
		Terminal.Name.clone()
	} else {
		Terminal.Title.clone()
	};

	let TitleSource = if Terminal.Title.is_empty() { 1 } else { 2 };

	json!({
		"color": Value::Null,
		"cwd": Terminal.GetWorkingDirectory(),
		"environmentVariableCollections": Value::Null,
		"fixedDimensions": Value::Null,
		"hasChildProcesses": false,
		"hideFromUser": false,
		"icon": Value::Null,
		"id": Terminal.Identifier,
		"isFeatureTerminal": false,
		"isOrphan": IsOrphan,
		"pid": Terminal.OSProcessIdentifier.unwrap_or(0),
		"shellIntegrationNonce": Terminal.ShellIntegrationNonce.clone(),
		"title": Title,
		"titleSource": TitleSource,
		"type": Value::Null,
		"workspaceId": WorkspaceID,
		"workspaceName": WorkspaceName,
	})
}

use serde_json::{Value, json};

use crate::ApplicationState::DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO;
