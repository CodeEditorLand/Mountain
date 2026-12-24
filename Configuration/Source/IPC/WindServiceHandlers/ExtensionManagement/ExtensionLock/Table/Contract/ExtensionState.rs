//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Contract::ExtensionState: lock state for one extension
//!

use std::collections::VecDeque;

use super::Waiter;

/// Lock state for one extension id.
#[derive(Default)]
pub struct Struct {
	/// The request currently holding the lock, if any.
	pub Held:Option<String>,

	/// The window that currently holds the lock, when known.
	pub HeldWindow:Option<String>,

	/// Requests waiting for the lock, in arrival order.
	pub Waiters:VecDeque<Waiter::Struct>,
}
