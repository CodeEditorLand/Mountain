//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::MachineIDOf: `IUserDataSyncResourceProviderService:getMachineId`

/// `IUserDataSyncResourceProviderService:getMachineId`.
pub fn Fn(
	Arguments: &[serde_json::Value],
) -> Result<serde_json::Value, String> {
	if super::super::State::UsableStore::Fn().is_none() {
		return Ok(serde_json::Value::Null);
	}

	let Handle = Arguments.first().ok_or_else(|| {
		String::from("getMachineId expects a sync resource handle")
	})?;

	let _Uri =
		Handle.get("uri").and_then(super::UriString::Fn).ok_or_else(|| {
			String::from(
				"getMachineId expects handle.uri (a URI-shaped resource)",
			)
		})?;

	let Machine =
		super::super::State::WithStore::Fn("getMachineId", |Entries| {
			let Machine = Entries
				.get("machine")
				.and_then(serde_json::Value::as_str)
				.map(str::to_string);

			Ok(Machine)
		})?;

	Ok(match Machine {
		Some(Machine) => serde_json::Value::String(Machine),

		None => serde_json::Value::Null,
	})
}
