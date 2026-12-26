//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SCM::ResolveRootURI: root URI resolution

/// Converts the notification `rootUri`/`root_uri` value into the string the
/// `CreateSourceControl` DTO expects, falling back to `file:///`.
pub(in super::super) fn Fn(RootURI:&Value) -> String {

	match RootURI {
		Value::String(Text) => Text.clone(),

		Value::Object(Components) => {
			super::BuildURLFromComponents::Fn(Components)
				.or_else(|| {
					Components
						.get("external")
						.and_then(Value::as_str)
						.map(str::to_string)
				})
				.or_else(|| {
					Components
						.get("path")
						.and_then(Value::as_str)
						.filter(|Path| Path.starts_with('/'))
						.map(|Path| format!("file://{}", Path))
				})
				.unwrap_or_else(|| "file:///".to_string())
		},

		_ => "file:///".to_string(),
	}
}

use serde_json::Value;
