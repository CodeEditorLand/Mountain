//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Runtime::Property: generated property lookup

/// Finds the generated property row for `Key`.
pub(crate) fn Find(Key:&str) -> Option<&'static GeneratedProperty> {

	crate::Generated_ConfigurationModel::PROPERTIES
		.binary_search_by(|Row| Row.Key.cmp(Key))
		.ok()
		.map(|Index| &crate::Generated_ConfigurationModel::PROPERTIES[Index])
}

/// Returns `true` when the generated property table is strictly sorted by key.
pub(crate) fn IsSorted() -> bool {

	crate::Generated_ConfigurationModel::PROPERTIES
		.windows(2)
		.all(|Pair| Pair[0].Key < Pair[1].Key)
}

use crate::Generated_ConfigurationModel::Property as GeneratedProperty;
