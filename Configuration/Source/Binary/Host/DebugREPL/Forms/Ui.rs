//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Ui: workbench command bridge
//!
//! ## Contract
//!
//! - `Fn(<Request>) -> String`: always answers `err {"error":"unavailable:
//!   ...","kind":"unavailable"}` in this MVP, naming the exact reason: VS
//!   Code workbench commands (`vscode.commands.executeCommand`) are executed
//!   by the renderer's command service, Mountain exposes no Rust-side command
//!   executor, and this build ships no JS command-runner global to call
//!   through `eval`.
//!
//! ## Limits
//!
//! - Extension point: once Sky exposes a command-runner global (for example
//!   `window.__LAND_REPL__.executeCommand(id, args)`), `Ui::Fn` should build a
//!   JS expression with that call and reuse `Forms::Eval`'s `Script` +
//!   `Callbacks` path; alternatively a Mountain dispatch arm that forwards to
//!   Cocoon would make `call <method>` work. Until then `eval` can reach the
//!   page directly and `call` covers every Mountain IPC method.

/// Answers the `ui` form with an explicit `unavailable` error.
pub fn Fn(_Request:&Request::Struct) -> String {
	Reply::Err(Failure::New(
		"unavailable",
		"unavailable: workbench commands (vscode.commands.executeCommand) run \
		 inside the renderer's command service; Mountain has no Rust-side \
		 command executor and this build ships no JS command bridge. Use \
		 `eval <js>` to reach the page, or `call <method> [params-json]` for \
		 Mountain IPC methods. Extension point: Forms::Ui -> Forms::Eval once \
		 Sky exposes a command-runner global.",
	))
}

use super::super::{Reply, Reply::Failure, Request};
