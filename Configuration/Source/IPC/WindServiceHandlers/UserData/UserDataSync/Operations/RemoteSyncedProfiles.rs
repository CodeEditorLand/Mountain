//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::RemoteSyncedProfiles: `IUserDataSyncResourceProviderService:getRemoteSyncedProfiles`

/// `IUserDataSyncResourceProviderService:getRemoteSyncedProfiles`.
pub fn Fn() -> Result<serde_json::Value, String> {
	if super::super::State::UsableStore::Fn().is_none() {
		return Ok(json!([]));
	}

	super::super::State::WithStore::Fn("getRemoteSyncedProfiles", |Entries| {
		let Profiles = Entries
			.get("resources")
			.and_then(serde_json::Value::as_object)
			.and_then(|Resources| Resources.get("profiles"))
			.and_then(|Entry| Entry.get("content"))
			.and_then(serde_json::Value::as_str)
			.and_then(|Content| {
				serde_json::from_str::<serde_json::Value>(Content).ok()
			})
			.and_then(|Value| Value.get("profiles").cloned())
			.unwrap_or(json!([]));

		Ok(Profiles)
	})
}

use serde_json::json;
