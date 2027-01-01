//! # LibraryMountain::Environment::Workspace::RemoteAuthority::Name: remote name derivation

/// The remote name: the authority prefix before the first `+`, or the whole
/// authority when it has none; `None` when no authority is set.
pub fn Fn() -> Option<String> {
	super::Authority::Fn().map(|Authority| {
		match Authority.split_once('+') {
			Some((Name, _)) => Name.to_string(),

			None => Authority,
		}
	})
}
