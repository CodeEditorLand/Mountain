//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::Fired: fn

/// Records one changed-state label.
pub fn Fn(Name:&str) {

	let mut Guard = super::Shared::Fn().lock();

	if !Guard.Fired.iter().any(|Label| Label == Name) {
		Guard.Fired.push(String::from(Name));
	}
}
