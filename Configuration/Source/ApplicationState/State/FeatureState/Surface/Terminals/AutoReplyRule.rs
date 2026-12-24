//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::AutoReplyRule: AutoReplyRule

/// Auto-reply rule stored by `localPty:installAutoReply`.
/// When the PTY reader task encounters a line containing `Match`, it
/// immediately writes `Answer` back to the PTY input channel. This is
/// used by VS Code's shell-integration layer for pseudo-tty prompts
/// (e.g. sudo password prompts that fire before the shell prompt is
/// restored). `UseCustomAnswer` marks an answer supplied by the user
/// (`true`) rather than a default (`false`): a custom rule takes precedence
/// over a default rule with the same `Match`, and when any custom rule matches
/// an output chunk only custom rules are sent.
#[derive(Clone, Debug)]
pub struct Struct {
	/// Text fragment to match against PTY output lines.
	pub Match:String,

	/// Response text to write back when `Match` is found.
	pub Answer:String,

	/// Whether the answer was provided by the user (vs. a default).
	pub UseCustomAnswer:bool,
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO;
use crate::dev_log;
