//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState: TerminalState
//!
//! ## Contract
//!
//! - `TerminalsTerminalState`: active terminals state.
//!   - Default (`not(feature = "ReactorTerminalState")`): one `Inner:
//!     Arc<Mutex<Terminals>>` owns the `ActiveTerminals` map, revived id map,
//!     auto-reply rules and identifier counter.
//!   - `ReactorTerminalState`: a cheaply cloneable `Reactor::Handle::Handle`.
//!     The typed `TerminalRegistryReactor` solely owns the registry once
//!     started and publishes immutable snapshots through `Reactor::Latest`.
//!     Reads borrow the latest snapshot with no mutex; registry mutations,
//!     identifier allocation, revived-id bookkeeping, auto-reply rules and
//!     per-terminal DTO updates are typed commands sent through the handle's
//!     async write gate.
//! - `Get`, `GetAll`, `Count`, `Contains`, `GetArc`, `Identifiers`,
//!   `ActiveIdentities` and `ReadAutoReplies` are synchronous in both modes.
//! - `Default` never spawns a task: a reactor-mode handle starts with an empty
//!   registry snapshot and lazily starts its actor on the first async write
//!   through a shared `tokio::sync::OnceCell`, so `default()` is valid outside
//!   a Tokio runtime.
//!
//! ## Reactor-mode signature changes
//!
//! - `AddOrUpdate`, `Remove`, `Clear` and `GetNextTerminalIdentifier` are
//!   `async fn` under `ReactorTerminalState`; each awaits the owning actor's
//!   reply after the new snapshot has been published. Default-mode signatures
//!   and bodies are unchanged.
//! - `Remove` replies with the removed `Arc<TerminalStateDTO>` under
//!   `ReactorTerminalState` (default returns `()`); `DisposeTerminal` uses it
//!   to drop the PTY handle.
//! - `GetArc` returns `Option<Arc<TerminalStateDTO>>` under
//!   `ReactorTerminalState` (default returns `Option<Arc<Mutex<_>>>`). The
//!   reactor-mode handle is an immutable snapshot value, not a mutable lock
//!   guard; writers must use the typed update methods instead.
//! - The closure mutators `with_active`, `with_active_mut`, `with_revived` and
//!   `with_auto_replies` exist only in default mode. Reactor mode replaces them
//!   with `Get`/`GetAll` reads and typed `UpdateTitle`, `UpdateShellType`,
//!   `UpdateCWD`, `Start`, `AppendOutput`, `InsertRevivedID`, `PopRevivedID`,
//!   `InstallAutoReply` and `ClearAutoReplies` commands.
//!
//! ## Limits
//!
//! - Reactor mode owns one actor task; dropping every handle closes the mailbox
//!   and ends that task.
//! - Snapshots are immutable maps of `Arc<TerminalStateDTO>` values: a write
//!   publishes a new map that shares every unchanged terminal with previous
//!   snapshots. The touched terminal's DTO is cloned once per publish so
//!   readers never observe a partially mutated terminal.

/// Active terminals state containing terminals by ID with next identifier
/// counter.
#[derive(Clone)]
pub struct TerminalsTerminalState {
	/// Single mutex guarding every terminal-state invariant.
	#[cfg(not(feature = "ReactorTerminalState"))]
	Inner: Arc<Mutex<Terminals>>,

	/// Handle to the terminal registry reactor that owns every terminal-state
	/// invariant once started.
	#[cfg(feature = "ReactorTerminalState")]
	Reactor: self::Reactor::Handle::Handle,
}

pub mod ImplDefault;

#[cfg(not(feature = "ReactorTerminalState"))]
pub mod with_active;

#[cfg(not(feature = "ReactorTerminalState"))]
pub mod with_active_mut;

#[cfg(not(feature = "ReactorTerminalState"))]
pub mod with_revived;

#[cfg(not(feature = "ReactorTerminalState"))]
pub mod with_auto_replies;

pub mod GetNextTerminalIdentifier;

pub mod GetAll;

pub mod Get;

pub mod GetArc;

pub mod AddOrUpdate;

pub mod Remove;

pub mod Clear;

pub mod Count;

pub mod Contains;

pub mod ReadAutoReplies;

pub mod ReadTerminal;

pub mod Identifiers;

pub mod ActiveIdentities;

#[cfg(feature = "ReactorTerminalState")]
pub mod InstallAutoReply;

#[cfg(feature = "ReactorTerminalState")]
pub mod ClearAutoReplies;

#[cfg(feature = "ReactorTerminalState")]
pub mod InsertRevivedID;

#[cfg(feature = "ReactorTerminalState")]
pub mod PopRevivedID;

#[cfg(feature = "ReactorTerminalState")]
pub mod UpdateTitle;

#[cfg(feature = "ReactorTerminalState")]
pub mod UpdateShellType;

#[cfg(feature = "ReactorTerminalState")]
pub mod UpdateCWD;

#[cfg(feature = "ReactorTerminalState")]
pub mod Start;

#[cfg(feature = "ReactorTerminalState")]
pub mod AppendOutput;

/// Typed terminal registry reactor (only compiled under
/// `ReactorTerminalState`).
#[cfg(feature = "ReactorTerminalState")]
pub mod Reactor;

use std::sync::Arc;

#[cfg(not(feature = "ReactorTerminalState"))]
#[cfg(not(feature = "ReactorTerminalState"))]
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
		State::FeatureState::Surface::Terminals::Terminals::TerminalsTerminals as Terminals,
	},
	dev_log,
};
