//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::StoreRecord::Open: opens the shared Land sync store record

/// Opens the shared Land sync store record.
pub fn Fn() -> Result<Hosted::Persistence::Store::Store, String> {
	let Root = super::super::StoreRoot::Fn::Fn();

	let Text = Root.to_string_lossy();

	if Text.starts_with("http://") || Text.starts_with("https://") {
		return Err(super::super::StoreRoot::RefuseHttp::Fn(&Text));
	}

	Hosted::Persistence::Store::Store::Open(
		&Root,
		Hosted::Persistence::Options::Options::New(
			super::super::StoreRoot::Schema::Const,
		),
	)
	.map_err(|Error| Error.to_string())
}
