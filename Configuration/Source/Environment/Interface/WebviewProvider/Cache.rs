//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache: webview content cache
//!
//! ## Contract
//!
//! - `Get(<ExtensionIdentifier>, <ViewType>) -> Option<String>`: returns the
//!   last HTML cached for that `(extension, view type)` pair, if any.
//! - `Put(<ExtensionIdentifier>, <ViewType>, <HTML>)`: stores the HTML for that
//!   pair, replacing an existing entry and evicting the oldest entry when the
//!   cache is at capacity (64 entries).
//! - `Clear()`: drops every cached entry.
//! - `MUST` be process-wide and bounded so repeated panel open/close cycles do
//!   not grow memory without limit.
//!
//! ## Limits
//!
//! - In-memory only: entries do not survive a process restart.
//! - Eviction is by oldest insertion timestamp, not true LRU; `Get` does not
//!   refresh the timestamp.
//! - A key is an opaque `(extension, view type)` pair; panels with the same
//!   pair share one cached payload even if their other options differ.
//!
//! Because: creating a webview panel used to start from an empty document
//! after every close/reopen; caching the last HTML lets the next panel of the
//! same kind paint immediately while the extension re-renders.

pub mod Operations;
pub mod State;

#[cfg(test)]
mod Test;
