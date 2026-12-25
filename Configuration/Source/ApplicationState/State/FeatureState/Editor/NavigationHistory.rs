//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory: the back and forward history
//!
//! ## Contract
//!
//! - `CanGoBack() -> bool`: `true` when the stack is non-empty and `Index > 0`.
//! - `CanGoForward() -> bool`: `true` when the stack is non-empty and `Index +
//!   1 < len`.
//! - `GoBack() -> Option<String>` and `GoForward() -> Option<String>`: move the
//!   cursor one entry and return the URI now active.
//! - `Push(<URI>) -> ()`: truncates the forward tail at `Index + 1` and appends
//!   `<URI>`, making it the active entry.
//! - `Clear() -> ()` empties the stack; `GetStack() -> Vec<String>` returns the
//!   URIs oldest first.
//! - `MUST` keep `Index` pointing at the active entry, and at 0 when the stack
//!   is empty.
//! - `MUST` read and move the stack and its cursor under one lock, so a
//!   concurrent reader never sees one without the other and there is no
//!   lock-order rule between the stack and the cursor (mechanism: one
//!   `Mutex<History>`; the former two-lock `Stack`/`Index` TOCTOU is gone).
//! - Refuses a step past either end: `GoBack` at `Index == 0` and `GoForward`
//!   at the last entry return `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Does not deduplicate entries or cap the stack length.
//! - `GoBack` and `GoForward` return the URI now active, not the one left.
//!
//! Because: the stack and the cursor are one invariant - a cursor without its
//! stack names no entry - so they share one lock and no lock order exists.

mod History;

pub mod NavigationHistoryState;

#[cfg(test)]
mod Test;

use std::sync::Arc;

use parking_lot::Mutex;

use crate::dev_log;
