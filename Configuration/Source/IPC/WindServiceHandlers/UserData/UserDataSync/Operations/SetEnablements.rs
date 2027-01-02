//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::SetEnablements: `userDataSyncMachines:setEnablements`

/// `userDataSyncMachines:setEnablements`.
pub fn Fn(
	Arguments: &[serde_json::Value],
) -> Result<serde_json::Value, String> {
	let _Store = super::super::State::RequireStore::Fn("setEnablements")?;

	let _Enablements = Arguments.first().ok_or_else(|| {
		String::from("setEnablements expects the enablements list at index 0")
	})?;

	let Guard = super::super::State::Shared::Fn().lock();

	if !Guard.Machines.iter().any(|Machine| Machine.IsCurrent) {
		return Err(String::from(
			"setEnablements requires a current machine registration (addCurrentMachine)",
		));
	}

	Ok(serde_json::Value::Null)
}
