//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Contract::Waiter: one queued lock request

/// One queued lock request.
pub struct ContractWaiterRow {
	/// The request id the window passed to `acquire`.
	pub RequestID: String,

	/// The window that made the request, when the proxy supplied one.
	pub WindowID: Option<String>,

	/// Wakes the waiting `acquire` future when the lock is handed to it.
	pub Sender: oneshot::Sender<()>,
}

use tokio::sync::oneshot;
