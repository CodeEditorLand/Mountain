//! # LibraryMountain::RPC::Service::Terminals::IsAttached: provider attachment check

use super::super::Struct;

impl Struct {
	/// Returns whether a provider is attached.
	pub fn IsAttached(&self) -> bool { self.Provider.is_some() }
}
