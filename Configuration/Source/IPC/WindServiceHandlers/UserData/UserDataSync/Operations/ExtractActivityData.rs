//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::ExtractActivityData: `userDataSync:extractActivityData`

/// `userDataSync:extractActivityData`.
pub fn Fn(
	Arguments: &[serde_json::Value],
) -> Result<serde_json::Value, String> {
	let _Store = super::super::State::RequireStore::Fn("extractActivityData")?;

	let Source =
		Arguments.first().and_then(super::UriString::Fn).ok_or_else(|| {
			String::from("extractActivityData expects a source URI")
		})?;

	let Destination =
		Arguments.get(1).and_then(super::UriString::Fn).ok_or_else(|| {
			String::from("extractActivityData expects a destination URI")
		})?;

	let Document = super::super::LocalData::ReadTarget::Fn(&Source)?;

	super::super::LocalData::WriteTarget::Fn(&Destination, &Document)?;

	Ok(serde_json::Value::Null)
}
