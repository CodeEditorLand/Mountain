//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::OpenState: opens the state record

/// Opens the state record.
pub fn Fn() -> Result<Hosted::Persistence::Store::Store, String> {
	Hosted::Persistence::Store::Store::Open(
		super::StatePath::Fn(),
		Hosted::Persistence::Options::Options::New(super::StateSchema::Const),
	)
	.map_err(|Error| format!("sync state record unavailable: {Error}"))
}
