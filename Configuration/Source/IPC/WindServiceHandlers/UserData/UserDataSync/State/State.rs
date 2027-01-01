//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::State: struct

/// The one shared-process sync state.
#[derive(Clone, Debug, Default)]
pub struct State {

	/// The store in use (the active product store, or the switched one).
	pub Store: StoreConfiguration,

	/// The signed-in account (empty token when none).
	pub Account: Account,

	/// The machine registry.
	pub Machines: Vec<Machine>,

	/// The operation table.
	pub Operations: Vec<Operation>,

	/// The auto-sync enablement.
	pub AutoSyncEnabled: bool,

	/// The last sync time (unix ms) the workbench reports.
	pub LastSyncTime: Option<i64>,

	/// Changed-state labels not yet consumed.
	pub Fired: Vec<String>,
}

use super::Account;

use super::Machine;

use super::Operation;

use super::StoreConfiguration;
