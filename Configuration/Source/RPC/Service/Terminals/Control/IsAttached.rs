//! # LibraryMountain::RPC::Service::Terminals::IsAttached: provider attachment check

impl ServiceTerminalsRow {

	/// Returns whether a provider is attached.
	pub fn IsAttached(&self) -> bool { self.Provider.is_some() }
}

use super::super::ServiceTerminalsRow;
