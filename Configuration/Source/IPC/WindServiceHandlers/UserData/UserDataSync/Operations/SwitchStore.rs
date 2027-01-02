//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::SwitchStore: `userDataSyncStoreManagement:switch`

/// `userDataSyncStoreManagement:switch`.
pub fn Fn(
	Arguments: &[serde_json::Value],
) -> Result<serde_json::Value, String> {
	let Store = super::super::State::RequireStore::Fn("switch")?;

	let Kind =
		Arguments.first().and_then(serde_json::Value::as_str).ok_or_else(
			|| String::from("switch expects the store type at index 0"),
		)?;

	if !Store.CanSwitch {
		return Err(String::from(
			"switch rejects: configurationSync.store.canSwitch is false",
		));
	}

	if Kind != "stable" && Kind != "insiders" {
		return Err(format!("switch rejects unknown store type {Kind}"));
	}

	let mut Guard = super::super::State::Shared::Fn().lock();

	let Url = match Kind {
		"insiders" => Store.InsidersUrl.clone(),

		_ => Store.StableUrl.clone(),
	};

	Guard.Store = Store;

	Guard.Store.Url = Url;

	Ok(serde_json::Value::Null)
}
