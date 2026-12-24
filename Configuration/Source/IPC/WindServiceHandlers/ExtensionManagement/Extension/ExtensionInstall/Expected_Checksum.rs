//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Expected_Checksum: read a supplied SHA-256 digest
//!

/// A SHA-256 digest supplied by the install argument object, when present.
pub(super) fn Fn(Args:&[Value]) -> Option<String> {
	let First = Args.first()?;

	for Key in ["sha256", "checksum", "hash"] {
		if let Some(Text) = First.get(Key).and_then(Value::as_str) {
			let Text = Text.trim();

			if Text.len() == 64
				&& Text.chars().all(|Character| Character.is_ascii_hexdigit())
			{
				return Some(Text.to_string());
			}
		}
	}

	None
}

use serde_json::Value;
