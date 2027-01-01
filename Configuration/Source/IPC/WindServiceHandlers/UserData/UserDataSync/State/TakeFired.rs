//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::TakeFired: fn

/// Whether a changed-state label was recorded, consuming it.
pub fn Fn(Name:&str) -> bool {

	let mut Guard = super::Shared::Fn().lock();

	let Position = Guard.Fired.iter().position(|Label| Label == Name);

	match Position {
		Some(Position) => {
			Guard.Fired.remove(Position);

			true
		},

		None => false,
	}
}
