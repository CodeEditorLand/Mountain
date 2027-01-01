//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::State::Policy::Definitions: watched definitions
//!
//! ## Contract
//!
//! - `Fn() -> &'static Mutex<BBTreeMap<String, Kind::Enum>>`: the watched
//!   definition table, seeded with the upstream control definitions.
//!
//! ## Limits
//!
//! - Initializes `Watched::Const` once; later calls return the same table.

/// The watched definition table, seeded with the upstream control definitions.
pub fn Fn() -> &'static Mutex<BBTreeMap<String, Kind::PolicyKindEnum>> {

	Watched::Const.get_or_init(|| {
		let mut Table = BBTreeMap::new();

		for (Key, Kind) in Controls::Fn() {
			Table.insert((*Key).to_string(), *Kind);
		}

		Mutex::new(Table)
	})
}


use parking_lot::Mutex;

use super::{Controls, Kind, Watched};

use bbtree::unsync::BBTreeMap;
