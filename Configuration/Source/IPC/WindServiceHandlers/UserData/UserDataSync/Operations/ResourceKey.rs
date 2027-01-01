//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::ResourceKey: fn

/// One sync resource key from a `syncResource` object.
pub fn Fn(Value: &serde_json::Value) -> Option<String> {
	let Resource = Value.get("resource")?.as_str()?;

	Some(String::from(Resource))
}
