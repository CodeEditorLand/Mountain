//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::GetRemoteActivityData: `userDataSync:getRemoteActivityData`

/// `userDataSync:getRemoteActivityData`.
pub fn Fn(
	Arguments: &[serde_json::Value],
) -> Result<serde_json::Value, String> {
	let _Store =
		super::super::State::RequireStore::Fn("getRemoteActivityData")?;

	let Location =
		Arguments.first().and_then(super::UriString::Fn).ok_or_else(|| {
			String::from("getRemoteActivityData expects a target URI")
		})?;

	let Document = super::super::State::WithStore::Fn(
		"getRemoteActivityData",
		|Entries| {
			let Resources = Entries
				.get("resources")
				.and_then(serde_json::Value::as_object)
				.cloned()
				.unwrap_or_default();

			Ok(json!({ "resources": Resources }))
		},
	)?;

	super::super::LocalData::WriteTarget::Fn(&Location, &Document)?;

	Ok(serde_json::Value::Null)
}

use serde_json::json;
