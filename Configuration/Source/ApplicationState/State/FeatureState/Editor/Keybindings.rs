//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings: the registered keybindings
//!
//! ## Contract
//!
//! - `KeybindingState`: holds dynamic keybinding entries in insertion order.
//! - `AddKeybinding(<CommandID>, <Keybinding>, <When>)`: removes every entry
//!   for `<CommandID>` and appends one with `Source: None`.
//! - `AddKeybindingFromSource(<CommandID>, <Keybinding>, <When>, <Source>)`:
//!   replaces only the entry with the same command and source.
//! - `RemoveKeybindingsBySource(<Source>) -> usize`: removes every entry from
//!   `<Source>` and returns the count removed.
//! - `RemoveKeybinding`/`LookupKeybinding`/`GetAllKeybindings`: remove by
//!   command, return the first matching binding, or clone all entries.
//! - Every mutation bumps `Revision`; `GetResolvedCache`/`SetResolvedCache`
//!   hold the resolved rule list keyed by that revision and the user
//!   `keybindings.json` file stamp, so callers never rebuild an unchanged list.
//! - `MUST` keep the entry list and the resolved cache behind one mutex
//!   (`Inner: Arc<Mutex<Keybindings>>`): a cache write and an entry mutation
//!   cannot interleave, and there is no second lock to order.
//!
//! ## Limits
//!
//! - Does not validate key expressions or when-clauses.
//! - `LookupKeybinding` returns the first matching entry when several sources
//!   bind the same command.
//! - The cache stores the serialized JSON `Value`; a hit still clones it to
//!   return an owned value to the caller.

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use parking_lot::Mutex;
use serde::Deserialize;
use serde::Serialize;
use crate::dev_log;

pub mod ResolvedKeybindingStamp;
mod ResolvedKeybindingCache;
pub mod KeybindingEntry;
mod Keybindings;
pub mod KeybindingState;
