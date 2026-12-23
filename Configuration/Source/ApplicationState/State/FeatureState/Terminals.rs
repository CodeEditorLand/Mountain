//! # LibraryMountain::ApplicationState::State::FeatureState::Terminals: active terminal state
//!
//! ## Contract
//!
//! - `TerminalState`: holds a single `Inner: Arc<Mutex<Terminals>>` where
//!   `Terminals` carries `ActiveTerminals` (id ->
//!   `Arc<Mutex<TerminalStateDTO>>`), `NextTerminalIdentifier` (counter
//!   starting at 1), `RevivedIDMap` (old -> new ids) and the session-wide
//!   `AutoReplies` rules. `MUST` keep all four fields behind that one mutex;
//!   callers never touch them directly.
//! - Closure accessors: `with_active(<F>)`, `with_active_mut(<F>)`,
//!   `with_revived(<F>)` and `with_auto_replies(<F>)` run `<F>` with the
//!   relevant field while `Inner` is locked.
//! - `GetNextTerminalIdentifier() -> u64`: returns the current counter value
//!   and increments it under the lock.
//! - `GetAll() -> HashMap<u64, TerminalStateDTO>` and `Get(<ID>) ->
//!   Option<TerminalStateDTO>`: clones taken under each terminal's mutex;
//!   `GetArc(<ID>) -> Option<Arc<Mutex<TerminalStateDTO>>>` returns the shared
//!   handle itself.
//! - `AddOrUpdate(<ID>, <Terminal>) -> ()`: wraps `<Terminal>` in a new
//!   `Arc<Mutex<_>>`, replacing any previous handle for `<ID>`.
//! - `Remove(<ID>) -> ()`, `Clear() -> ()`, `Count() -> usize` and
//!   `Contains(<ID>) -> bool`: mutate and report the table.
//! - `MUST` keep `RevivedIDMap` untouched by the methods here: this type never
//!   reads or removes its entries, so consumers own the pop-on-read discipline
//!   through `with_revived`.
//! - Refuses an unknown `<ID>`: `Get` and `GetArc` return `None` (mechanism:
//!   `Option`).
//!
//! ## Limits
//!
//! - The id counter is guarded by the single `Inner` mutex; ids are unique but
//!   carry no cross-thread ordering guarantee.
//! - `AddOrUpdate` and `Clear` ignore the `Result` from `BBTreeMap::insert` and
//!   the return of `remove`, so a failed mutation is not reported.
//! - `GetAll` collects into a `HashMap`, so its iteration order is unspecified.
//! - `AutoReplyRule::UseCustomAnswer` is consulted: a user-custom rule (`true`)
//!   replaces a default rule (`false`) with the same `Match` at install time,
//!   and the PTY reader sends only matching custom rules when any custom rule
//!   matches a chunk, otherwise every matching default rule.

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use parking_lot::Mutex;

use crate::{
	ApplicationState::DTO::TerminalStateDTO::TerminalStateDTO,
	dev_log,
};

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
pub struct AutoReplyRule {
	/// Text fragment to match against PTY output lines.
	pub Match:String,

	/// Response text to write back when `Match` is found.
	pub Answer:String,

	/// Whether the answer was provided by the user (vs. a default).
	pub UseCustomAnswer:bool,
}

/// State carried behind the single `TerminalState` mutex.
pub struct Terminals {
	/// Active terminals organized by ID.
	pub ActiveTerminals:BBTreeMap<u64, Arc<Mutex<TerminalStateDTO>>>,

	/// Map from old (pre-reload) terminal ID to newly assigned ID.
	/// Populated by `localPty:reviveTerminalProcesses`; consumed by
	/// `localPty:getRevivedPtyNewID`. Each entry is popped on first
	/// read so the map stays small across reloads.
	pub RevivedIDMap:BBTreeMap<u64, u64>,

	/// Auto-reply rules installed via `localPty:installAutoReply`.
	/// Shared across all terminals for the session. The PTY output
	/// reader in `Terminal::Provider::Trait` checks every output chunk against
	/// these rules and writes the answer back when a match is found.
	pub AutoReplies:Vec<AutoReplyRule>,

	/// Counter for generating unique terminal identifiers.
	pub NextTerminalIdentifier:u64,
}

/// Active terminals state containing terminals by ID with next identifier
/// counter.
#[derive(Clone)]
pub struct TerminalState {
	/// Single mutex guarding every terminal-state invariant.
	Inner:Arc<Mutex<Terminals>>,
}

impl Default for TerminalState {
	fn default() -> Self {
		dev_log!(
			"terminal",
			"[TerminalState] Initializing default terminal state..."
		);

		Self {
			Inner:Arc::new(Mutex::new(Terminals {
				ActiveTerminals:BBTreeMap::new(),

				AutoReplies:Vec::new(),

				NextTerminalIdentifier:1,

				RevivedIDMap:BBTreeMap::new(),
			})),
		}
	}
}

impl TerminalState {
	/// Runs `f` with the active-terminals map while `Inner` is locked.
	pub fn with_active<R>(
		&self,

		f:impl FnOnce(&BBTreeMap<u64, Arc<Mutex<TerminalStateDTO>>>) -> R,
	) -> R {
		let Guard = self.Inner.lock();

		f(&Guard.ActiveTerminals)
	}

	/// Runs `f` with the active-terminals map for mutation while `Inner` is
	/// locked.
	pub fn with_active_mut<R>(
		&self,

		f:impl FnOnce(&mut BBTreeMap<u64, Arc<Mutex<TerminalStateDTO>>>) -> R,
	) -> R {
		let mut Guard = self.Inner.lock();

		f(&mut Guard.ActiveTerminals)
	}

	/// Runs `f` with the revived-id map for mutation while `Inner` is locked.
	pub fn with_revived<R>(
		&self,

		f:impl FnOnce(&mut BBTreeMap<u64, u64>) -> R,
	) -> R {
		let mut Guard = self.Inner.lock();

		f(&mut Guard.RevivedIDMap)
	}

	/// Runs `f` with the auto-reply rules for mutation while `Inner` is
	/// locked.
	pub fn with_auto_replies<R>(
		&self,

		f:impl FnOnce(&mut Vec<AutoReplyRule>) -> R,
	) -> R {
		let mut Guard = self.Inner.lock();

		f(&mut Guard.AutoReplies)
	}

	/// Gets the next available unique identifier for a terminal instance.
	pub fn GetNextTerminalIdentifier(&self) -> u64 {
		let mut Guard = self.Inner.lock();

		let Identifier = Guard.NextTerminalIdentifier;

		Guard.NextTerminalIdentifier += 1;

		Identifier
	}

	/// Gets all active terminals.
	pub fn GetAll(&self) -> HashMap<u64, TerminalStateDTO> {
		let mut Result = HashMap::new();

		let Guard = self.Inner.lock();

		let _ = Guard.ActiveTerminals.scan::<u64, ()>(.., |ID, Terminal| {
			Result.insert(*ID, Terminal.lock().clone());

			std::ops::ControlFlow::Continue(())
		});

		Result
	}

	/// Gets a terminal by its ID.
	pub fn Get(&self, id:u64) -> Option<TerminalStateDTO> {
		let Guard = self.Inner.lock();

		Guard.ActiveTerminals.read(&id, |_, Terminal| Terminal.lock().clone())
	}

	/// Gets a terminal's Arc<Mutex<>> by its ID for direct manipulation.
	pub fn GetArc(&self, id:u64) -> Option<Arc<Mutex<TerminalStateDTO>>> {
		let Guard = self.Inner.lock();

		Guard.ActiveTerminals.read(&id, |_, Terminal| Terminal.clone())
	}

	/// Adds or updates a terminal.
	pub fn AddOrUpdate(&self, id:u64, terminal:TerminalStateDTO) {
		let Guard = self.Inner.lock();

		let _ =
			Guard.ActiveTerminals.insert(id, Arc::new(Mutex::new(terminal)));

		drop(Guard);

		dev_log!(
			"terminal",
			"[TerminalState] Terminal added/updated with ID: {}",
			id
		);
	}

	/// Removes a terminal by its ID.
	pub fn Remove(&self, id:u64) {
		let Guard = self.Inner.lock();

		Guard.ActiveTerminals.remove(&id);

		drop(Guard);

		dev_log!(
			"terminal",
			"[TerminalState] Terminal removed with ID: {}",
			id
		);
	}

	/// Clears all active terminals.
	pub fn Clear(&self) {
		let mut IDs = Vec::new();

		let Guard = self.Inner.lock();

		let _ = Guard.ActiveTerminals.scan::<u64, ()>(.., |ID, _| {
			IDs.push(*ID);

			std::ops::ControlFlow::Continue(())
		});

		for ID in IDs {
			Guard.ActiveTerminals.remove(&ID);
		}

		drop(Guard);

		dev_log!("terminal", "[TerminalState] All terminals cleared");
	}

	/// Gets the count of active terminals.
	pub fn Count(&self) -> usize {
		let mut Count = 0usize;

		let Guard = self.Inner.lock();

		let _ = Guard.ActiveTerminals.scan::<u64, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// Checks if a terminal exists.
	pub fn Contains(&self, id:u64) -> bool {
		let Guard = self.Inner.lock();

		Guard.ActiveTerminals.contains_key(&id)
	}
}
