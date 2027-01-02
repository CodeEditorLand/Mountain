//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::StoreRoot::IsLandStore: whether one store URL names a store Land hosts

/// Whether one store URL names a store Land hosts.
pub fn Fn(Url: &str) -> bool {
	let Value = super::Normalized::Fn(Url);

	Value == super::Scheme::Const
		|| Value.starts_with("file://")
		|| Value == "fiddee://"
		|| Value.contains("localhost")
}
