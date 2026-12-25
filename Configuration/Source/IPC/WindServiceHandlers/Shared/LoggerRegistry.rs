//! # LibraryMountain::IPC::WindServiceHandlers::Shared::LoggerRegistry: registered loggers
//!
//! ## Contract
//!
//! - `Register::Fn(Name: String, Resource: Value)`: stores the logger resource
//!   under `Name` (replaces an existing entry).
//! - `Deregister::Fn(Name: &str)`: removes the logger resource; an unknown name
//!   is a no-op.
//! - `List::Fn() -> Vec<Value>`: every registered resource, sorted by name.
//! - `RegisterFromArguments::Fn(Arguments: &[Value])`: reads the logger name
//!   from `Arguments[0]` (a string, or an object `name`/`id`) and the resource
//!   from `Arguments[1]` when present (else the `Arguments[0]` object),
//!   registers it; a missing name logs a warning and does nothing.
//! - `DeregisterFromArguments::Fn(Arguments: &[Value])`: removes the logger
//!   named by `Arguments[0]` (string or object `name`/`id`).
//! - `Clear::Fn()`: drops every registration and visibility record (tests).
//! - `SetVisibility::Fn(Name: String, Visible: bool)`: records the logger's
//!   visibility flag; `Visibility::Fn(Name: &str) -> Option<bool>` reads it.
//! - `SetVisibilityFromArguments::Fn(Arguments: &[Value]) -> Option<(String,
//!   bool)>`: reads the logger name from `Arguments[0]` (string, object
//!   `name`/`id`, or URI object `path`) and the flag from `Arguments[1]`
//!   (defaults to `true`); stores it and returns it, or logs a warning and
//!   returns `None` when the name is missing.
//! - `MUST` keep registrations in memory for the process lifetime only.
//!
//! ## Limits
//!
//! - Does not open log files or route per-logger output; `logger:*` message
//!   methods still forward to Mountain's `vscode-log` channel.
//! - Does not validate the resource shape beyond the logger name.
//! - Visibility is stored per logger name and does not hide or filter forwarded
//!   `vscode-log` lines (Mountain has a single log channel).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Table;

pub mod View;

#[cfg(test)]
mod Test;
