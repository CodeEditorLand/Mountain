//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::TerminalReplayEvent: build `IPtyHostProcessReplayEvent`
//!
//! ## Contract
//!
//! - `Fn(<TerminalState>, <Data>) -> Value`: returns the replay event object `{
//!   events: [{ cols, rows, data }], commands }` expected by VS Code's
//!   `BasePty.handleReplay` and `localPty.onProcessReplay`.
//! - `Data` is the terminal's bounded raw PTY output buffer. Self-contained
//!   Windows ConPTY screen-repaint blocks are stripped from the replay copy
//!   first (see `StripRepaintBlocks`); live output keeps the original bytes.
//!   Invalid UTF-8 is replaced lossily so replay never fails on a partial
//!   escape sequence.
//!
//! ## Limits
//!
//! - Replays the raw VT stream rather than an xterm-normalized snapshot; a
//!   stream whose earlier bytes were dropped at the buffer cap starts at the
//!   retained boundary.

/// Builds the VS Code replay event for a terminal's buffered output.
pub(crate) fn Fn(Terminal: &TerminalStateDTO, Data: &[u8]) -> Value {
	let ReplayData = StripRepaintBlocks(Data);

	json!({
		"commands": {
			"commands": [],
			"hasRichCommandDetection": false,
			"isWindowsPty": cfg!(target_os = "windows"),
			"promptInputModel": Value::Null,
		},
		"events": [{
			"cols": Terminal.Columns.max(1),
			"data": String::from_utf8_lossy(&ReplayData),
			"rows": Terminal.Rows.max(1),
		}],
	})
}

use serde_json::{Value, json};

use super::StripRepaintBlocks::Fn as StripRepaintBlocks;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO;
