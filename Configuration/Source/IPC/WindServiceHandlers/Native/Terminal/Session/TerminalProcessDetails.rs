//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::TerminalProcessDetails: build `IProcessDetails`
//!
//! ## Contract
//!
//! - `Fn(<TerminalState>, <IsOrphan>, <WorkspaceID>, <WorkspaceName>) -> Value`:
//!   builds the `IProcessDetails` object VS Code's `localPty` backend consumes
//!   for layout restore, session attach and persisted terminal state.
//! - Uses the live terminal's pid, cwd, title, shell integration nonce and
//!   restored-from id; never invents a pid.

/// Builds the VS Code `IProcessDetails` object for one active terminal.
pub(crate) fn Fn(
	Terminal:&TerminalStateDTO,

	IsOrphan:bool,

	WorkspaceID:&str,

	WorkspaceName:&str,
) -> Value {
	let Title = if Terminal.Title.is_empty() {
		Terminal.Name.clone()
	} else {
		Terminal.Title.clone()
	};

	let TitleSource = if Terminal.Title.is_empty() { 1 } else { 2 };

	json!({
		"id": Terminal.Identifier,
		"pid": Terminal.OSProcessIdentifier.unwrap_or(0),
		"title": Title,
		"titleSource": TitleSource,
		"cwd": Terminal.GetWorkingDirectory(),
		"workspaceId": WorkspaceID,
		"workspaceName": WorkspaceName,
		"isOrphan": IsOrphan,
		"icon": Value::Null,
		"color": Value::Null,
		"fixedDimensions": Value::Null,
		"environmentVariableCollections": Value::Null,
		"hideFromUser": false,
		"isFeatureTerminal": false,
		"type": Value::Null,
		"hasChildProcesses": false,
		"shellIntegrationNonce": Terminal.ShellIntegrationNonce.clone(),
	})
}

use serde_json::{Value, json};

use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO;
