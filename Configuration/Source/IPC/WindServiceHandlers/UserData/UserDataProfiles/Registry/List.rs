//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataProfiles::Registry::List: list profiles in insertion order

impl UserDataProfilesRegistryRow {

	/// Returns every stored profile in insertion order.
	pub(in crate::IPC::WindServiceHandlers::UserData::UserDataProfiles) fn List(
		&self,
	) -> Vec<Value> {
		self.Order
			.iter()
			.filter_map(|ID| self.Profiles.get(ID).cloned())
			.collect()
	}
}

use serde_json::Value;

use super::UserDataProfilesRegistryRow;
