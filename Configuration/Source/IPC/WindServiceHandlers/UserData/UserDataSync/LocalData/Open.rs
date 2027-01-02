//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::LocalData::Open: opens the local-version record

/// Opens the local-version record.
pub fn Fn() -> Result<Hosted::Persistence::Store::Store, String> {
	Hosted::Persistence::Store::Store::Open(
		super::Path::Fn(),
		Hosted::Persistence::Options::Options::New(
			super::super::StoreRoot::LocalSchema::Const,
		),
	)
	.map_err(|Error| format!("local sync record unavailable: {Error}"))
}
