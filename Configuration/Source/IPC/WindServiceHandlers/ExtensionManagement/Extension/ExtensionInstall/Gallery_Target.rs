//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Gallery_Target: parse a gallery identifier

/// The gallery identifier, optional version and optional target platform named
/// by `Args[0]`: a `publisher.name` string or an object with `id` (or
/// `identifier.id`), `version` and `properties.targetPlatform` (or a top-level
/// `targetPlatform`). Returns `None` for a local path, a `file:` URI or a
/// `.vsix`.
pub(super) fn Fn(Args:&[Value]) -> Option<(String, String, String)> {

	let (Identifier, Version, TargetPlatform) = match Args.first()? {
		Value::String(Text) => {
			(Text.trim().to_string(), String::new(), String::new())
		},

		Other => {
			let Identifier = Other
				.get("id")
				.and_then(Value::as_str)
				.or_else(|| {
					Other
						.get("identifier")
						.and_then(|Identifier| Identifier.get("id"))
						.and_then(Value::as_str)
				})?
				.trim()
				.to_string();

			let TargetPlatform = Other
				.get("properties")
				.and_then(|Properties| Properties.get("targetPlatform"))
				.or_else(|| Other.get("targetPlatform"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.trim()
				.to_string();

			(
				Identifier,

				Other
					.get("version")
					.and_then(Value::as_str)
					.unwrap_or("")
					.trim()
					.to_string(),

				TargetPlatform,
			)
		},
	};

	if Identifier.is_empty()

		|| !Identifier.contains('.')

		|| Identifier.contains('/')

		|| Identifier.contains('\\')

		|| Hosted::Text::Ends_Ignore_ASCII_Case::Fn(&Identifier, ".vsix")

		|| std::path::Path::new(&Identifier).exists()

	{
		return None;
	}

	Some((Identifier, Version, TargetPlatform))
}

use serde_json::Value;
