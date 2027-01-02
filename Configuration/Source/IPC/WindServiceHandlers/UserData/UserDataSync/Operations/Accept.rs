//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::Accept: `userDataSync:accept`

/// `userDataSync:accept`.
pub fn Fn(
	Arguments: &[serde_json::Value],
) -> Result<serde_json::Value, String> {
	let _Store = super::super::State::RequireStore::Fn("accept")?;

	let SyncResource = Arguments.first().ok_or_else(|| {
		String::from("accept expects [syncResource, resource, content, apply]")
	})?;

	let Key = super::ResourceKey::Fn(SyncResource).ok_or_else(|| {
		String::from(
			"accept expects syncResource.resource (the sync resource key)",
		)
	})?;

	let Uri =
		Arguments.get(1).and_then(super::UriString::Fn).ok_or_else(|| {
			String::from("accept expects a URI-shaped resource at index 1")
		})?;

	let Apply = Arguments.get(3).ok_or_else(|| {
		String::from("accept expects the apply flag at index 3")
	})?;

	let ApplyValid = Apply.is_boolean()
		|| Apply
			.as_object()
			.map(|Value| Value.contains_key("force"))
			.unwrap_or(false);

	if !ApplyValid {
		return Err(String::from(
			"accept apply must be a boolean or { force: boolean }",
		));
	}

	let Content = match Arguments.get(2) {
		Some(serde_json::Value::String(Content)) => Content.clone(),

		Some(serde_json::Value::Null) | None => String::new(),

		_ => {
			return Err(String::from(
				"accept content must be a string or null",
			));
		},
	};

	super::super::LocalData::Record::Fn(&Key, &Uri, &Content)?;

	Ok(serde_json::Value::Null)
}
