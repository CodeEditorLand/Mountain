//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::Operation: struct

/// One operation in the manual-sync / sync operation table.
#[derive(Clone, Debug, Default)]
pub struct Operation {

	/// Operation id (a UUID).
	pub Id: String,

	/// Whether the operation was stopped or cancelled.
	pub Cancelled: bool,
}
