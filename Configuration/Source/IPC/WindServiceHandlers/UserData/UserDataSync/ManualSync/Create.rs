//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::ManualSync::Create: `userDataSync:createManualSyncTask`

/// `userDataSync:createManualSyncTask`.
pub fn Fn() -> Result<serde_json::Value, String> {
	let _Store = super::super::State::RequireStore::Fn("createManualSyncTask")?;

	let Id = super::super::StoreRoot::Fn::NewSession();

	let mut Guard = super::super::State::Shared::Fn().lock();

	if Guard.AutoSyncEnabled {
		return Err(String::from(
			"Cannot start manual sync when sync is enabled",
		));
	}

	Guard.Operations.push(super::super::State::Operation {
		Cancelled: false,

		Id: Id.clone(),
	});

	Ok(serde_json::Value::String(Id))
}
