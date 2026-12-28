//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals: active terminal state
//!
//! ## Contract
//!
//! - `TerminalState`: holds a single `Inner: Arc<Mutex<Terminals>>` where
//!   `Terminals` carries `ActiveTerminals` (id ->
//!   `Arc<Mutex<TerminalStateDTO>>`), `NextTerminalIdentifier` (counter
//!   starting at 1), `RevivedIDMap` (old -> new ids) and the session-wide
//!   `AutoReplies` rules. `MUST` keep all four fields behind that one mutex;
//!   callers never touch them directly. This is the default (`not(feature =
//!   "ReactorTerminalState")`) mode.
//! - `ReactorTerminalState`: `TerminalState` holds a cheaply cloneable
//!   `TerminalState::Reactor::Handle::Handle`. One typed
//!   `TerminalRegistryReactor` owns all four registry fields once started and
//!   publishes immutable `Arc<Snapshot>` values through `Reactor::Latest`;
//!   synchronous readers borrow the latest snapshot with no mutex and every
//!   write (registry mutations, identifier allocation, revived-id bookkeeping,
//!   auto-reply rules and per-terminal DTO updates) is a typed command. See
//!   `TerminalState` for the reactor-mode signature changes.
//! - Closure accessors: `with_active(<F>)`, `with_active_mut(<F>)`,
//!   `with_revived(<F>)` and `with_auto_replies(<F>)` run `<F>` with the
//!   relevant field while `Inner` is locked.
//! - `GetNextTerminalIdentifier() -> u64`: returns the current counter value
//!   and increments it under the lock.
//! - `GetAll() -> HashMap<u64, TerminalStateDTO>` and `Get(<ID>) ->
//!   Option<TerminalStateDTO>`: clones taken under each terminal's mutex;
//!   `GetArc(<ID>) -> Option<Arc<Mutex<TerminalStateDTO>>>` returns the shared
//!   handle itself. Under `ReactorTerminalState`, `GetArc` returns the shared
//!   immutable `Arc<TerminalStateDTO>` snapshot handle instead.
//! - `AddOrUpdate(<ID>, <Terminal>) -> ()`: wraps `<Terminal>` in a new
//!   `Arc<Mutex<_>>`, replacing any previous handle for `<ID>`.
//! - `Remove(<ID>) -> ()`, `Clear() -> ()`, `Count() -> usize` and
//!   `Contains(<ID>) -> bool`: mutate and report the table.
//! - `MUST` keep `RevivedIDMap` untouched by the methods here: this type never
//!   reads or removes its entries, so consumers own the pop-on-read discipline
//!   through `with_revived` (default) or the typed `InsertRevivedID` /
//!   `PopRevivedID` commands (reactor mode).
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

pub mod AutoReplyRule;

pub mod Terminals;

pub mod TerminalState;

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use crate::{
	ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
	dev_log,
};
