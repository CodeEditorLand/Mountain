//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::Machine: struct

/// One machine registration `{ id, name, isCurrent }`.
#[derive(Clone, Debug, Default)]
pub struct Machine {

	/// Machine id.
	pub Id: String,

	/// Machine display name.
	pub Name: String,

	/// Whether this machine is the current one.
	pub IsCurrent: bool,
}
