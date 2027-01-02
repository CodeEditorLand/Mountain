//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::Command: Command
//!
//! ## Contract
//!
//! - `Command`: typed write commands accepted by the terminal registry reactor.
//! - Every command carries a one-shot `reply` that completes after the reactor
//!   has published the resulting snapshot (or after a read-only decision such
//!   as an absent-key lookup or an already-started terminal).
//! - `Remove` replies with the removed shared terminal handle so
//!   `DisposeTerminal` can drop it and close the PTY; absent ids reply `None`.
//! - `Start` replies with the terminal identity and replay bytes decided under
//!   the actor's atomic started/pending handoff; absent ids reply `None`.
//! - `AppendOutput` replies with `Some(true)` when the terminal was already
//!   started (emit live), `Some(false)` when the chunk was buffered before
//!   start, and `None` when the id is absent (callers treat that as emit live,
//!   matching `unwrap_or(true)`).
//!
//! ## Limits
//!
//! - The actor performs no I/O and never awaits; replies are sent synchronously
//!   from `handle`.

/// Typed commands accepted by the terminal registry reactor.
pub enum Command {
	/// Inserts or replaces a terminal and publishes a new snapshot.
	AddOrUpdate {
		/// Terminal identifier.
		id: u64,

		/// Complete terminal state to store.
		terminal: TerminalStateDTO,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes a terminal when present and replies with the removed handle.
	Remove {
		/// Terminal identifier.
		id: u64,

		/// Replies with the removed shared terminal, or `None` when absent.
		reply: oneshot::Sender<Option<Arc<TerminalStateDTO>>>,
	},

	/// Drops every active terminal.
	Clear {
		/// Completes after the empty snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Allocates the next unique terminal identifier.
	AllocateIdentifier {
		/// Replies with the allocated identifier.
		reply: oneshot::Sender<u64>,
	},

	/// Records a revived old-id to new-id mapping.
	InsertRevivedID {
		/// Pre-reload terminal id.
		old: u64,

		/// Newly assigned terminal id.
		new: u64,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Pops a revived mapping so each entry is consumed at most once.
	PopRevivedID {
		/// Pre-reload terminal id.
		old: u64,

		/// Replies with the mapped new id, or `None` when absent.
		reply: oneshot::Sender<Option<u64>>,
	},

	/// Installs an auto-reply rule with custom-over-default precedence.
	InstallAutoReply {
		/// Rule to install.
		rule: AutoReplyRule,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Clears every session-wide auto-reply rule.
	ClearAutoReplies {
		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Sets an existing terminal's dynamic title.
	UpdateTitle {
		/// Terminal identifier.
		id: u64,

		/// New title value.
		title: String,

		/// Reports whether the terminal existed.
		reply: oneshot::Sender<bool>,
	},

	/// Sets an existing terminal's shell type.
	UpdateShellType {
		/// Terminal identifier.
		id: u64,

		/// New shell type value.
		shell_type: Option<String>,

		/// Reports whether the terminal existed.
		reply: oneshot::Sender<bool>,
	},

	/// Sets an existing terminal's current working directory.
	UpdateCWD {
		/// Terminal identifier.
		id: u64,

		/// New working directory value.
		cwd: Option<PathBuf>,

		/// Reports whether the terminal existed.
		reply: oneshot::Sender<bool>,
	},

	/// Marks a terminal started and decides its replay atomically.
	Start {
		/// Terminal identifier.
		id: u64,

		/// Replies with identity and replay, or `None` when absent.
		reply: oneshot::Sender<Option<StartOutcome>>,
	},

	/// Buffers a pre-start output chunk or reports the started bit.
	AppendOutput {
		/// Terminal identifier.
		id: u64,

		/// Output bytes produced by the PTY reader.
		chunk: Vec<u8>,

		/// Replies `Some(started)` when present, `None` when absent.
		reply: oneshot::Sender<Option<bool>>,
	},
}

use std::{path::PathBuf, sync::Arc};

use tokio::sync::oneshot;

use super::StartOutcome::ReactorStartOutcome as StartOutcome;
use crate::ApplicationState::{
	DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	State::FeatureState::Surface::Terminals::AutoReplyRule::TerminalsAutoReplyRule as AutoReplyRule,
};
