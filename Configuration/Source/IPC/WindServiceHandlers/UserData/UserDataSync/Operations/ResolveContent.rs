//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::ResolveContent: `userDataSync:resolveContent` and the resource-provider `resolveContent`

/// `userDataSync:resolveContent` and the resource-provider `resolveContent`.
pub fn Fn(
	Arguments: &[serde_json::Value],
) -> Result<serde_json::Value, String> {
	let Uri = match Arguments.first().and_then(super::UriString::Fn) {
		Some(Uri) => Uri,

		None => return Ok(serde_json::Value::Null),
	};

	match super::super::LocalData::Content::Fn(&Uri) {
		Some(Content) => Ok(serde_json::Value::String(Content)),

		None => Ok(serde_json::Value::Null),
	}
}
