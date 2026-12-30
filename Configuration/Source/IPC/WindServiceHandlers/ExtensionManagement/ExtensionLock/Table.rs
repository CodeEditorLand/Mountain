//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table: process-wide
//! extension-lock table
//!
//! ## Contract
//!
//! - `Query::Map::Fn() -> &'static Mutex<BBTreeMap<String, ExtensionState>>`:
//!   returns the process-wide table, creating it on first call.
//! - `Lifecycle::GrantNext::Fn(State:&mut ExtensionState)`: pops waiters until
//!   one receives the wake-up, sets `Held`/`HeldWindow` to that waiter's
//!   `RequestID`/`WindowID` and returns; with no live waiter it clears both.
//! - `Lifecycle::DropState::Fn(Entries:&mut BBTreeMap<String, ExtensionState>,
//!   ExtensionID:&str)`: removes `ExtensionID`'s entry when `Held` is `None`
//!   and `Waiters` is empty.
//! - `Lifecycle::Release_Window::Fn(Entries:&mut BBTreeMap<String,
//!   ExtensionState>, WindowID:&str)`: drops every waiter owned by the window,
//!   clears a lock held by the window and hands it to the next waiter, then
//!   removes empty entries. The window-close lifecycle hook in Binary calls
//!   this through `Acquire::Lifecycle::Release_Window::Fn`.
//! - `MUST NOT` grant a waiter whose receiver was dropped (mechanism: `match`
//!   on `Sender::send`).
//! - Under `ReactorExtensionLock` the storage and lifecycle helpers below are
//!   not used: `Reactor` owns per-extension lock state in typed actor tasks.
//!
//! ## Limits
//!
//! - The table is in-process only: locks do not survive a restart and are not
//!   visible to another process.
//! - `GrantNext` does not check that the extension id exists and leaves `Held`
//!   as `None` when every waiter was cancelled.
//! - `DropState` only removes the entry it is called for; it never scans.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Contract;

pub mod State;

pub mod Query;

pub mod Lifecycle;

/// Opt-in `ReactorExtensionLock`: per-extension typed lock reactors behind a
/// router actor that solely owns the extension-id to actor-handle map.
#[cfg(feature = "ReactorExtensionLock")]
pub mod Reactor;
