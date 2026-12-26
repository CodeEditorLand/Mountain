//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetInstalled::Cache::CacheIndex: cache slot mapping

/// Maps an optional type filter to its cache slot.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetInstalled) fn Fn(
	TypeFilter:Option<u8>,
) -> usize {

	match TypeFilter {
		None => 0,

		Some(ExtensionTypeSystem::Const) => 1,

		Some(ExtensionTypeUser::Const) => 2,

		Some(_) => 0,
	}
}

use super::super::Contract::{ExtensionTypeSystem, ExtensionTypeUser};
