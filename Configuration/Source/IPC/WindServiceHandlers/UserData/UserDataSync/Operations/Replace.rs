//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::Replace: `userDataSync:replace`

/// `userDataSync:replace`.
pub fn Fn(
	Arguments: &[serde_json::Value],
) -> Result<serde_json::Value, String> {
	let _Store = super::super::State::RequireStore::Fn("replace")?;

	let Handle = Arguments
		.first()
		.ok_or_else(|| String::from("replace expects [handle]"))?;

	let Uri =
		Handle.get("uri").and_then(super::UriString::Fn).ok_or_else(|| {
			String::from("replace expects handle.uri (a URI-shaped resource)")
		})?;

	super::super::LocalData::Record::Fn("handle", &Uri, "")?;

	Ok(serde_json::Value::Null)
}
