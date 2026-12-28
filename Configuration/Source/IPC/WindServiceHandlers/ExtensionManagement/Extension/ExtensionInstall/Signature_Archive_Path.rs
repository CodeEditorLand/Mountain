//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Signature_Archive_Path: read an optional detached signature archive path

/// Returns the detached `.signature.zip` path supplied in the install
/// arguments, or `None` when absent, blank or not a string/path object.
///
/// The path is read from `Args[0]` (a local VSIX path object or gallery
/// identifier object) and `Args[1]` (the install options object), accepting
/// `signatureArchivePath`/`signatureArchive` and their PascalCase variants.
/// A `file:` URI or VS Code URI path is converted with `URI::file::ToPath`.
pub(super) fn Fn(Args:&[Value]) -> Option<PathBuf> {

	for Arg in Args.iter().take(2) {
		let Some(Fields) = Arg.as_object() else {
			continue;
		};

		for Key in [
			"signatureArchivePath",

			"SignatureArchivePath",

			"signatureArchive",

			"SignatureArchive",
		] {
			let Some(Field) = Fields.get(Key) else {
				continue;
			};

			let Text = match Field {
				Value::String(Text) => Some(Text.as_str()),

				Value::Object(Inner) => {
					["path", "fsPath", "external"]
						.iter()
						.find_map(|Key| Inner.get(*Key).and_then(Value::as_str))
				},

				_ => None,
			};

			let Some(Text) =
				Text.map(str::trim).filter(|Text| !Text.is_empty())

			else {
				continue;
			};

			return Some(
				crate::VSCode::base::common::uri::URI::file::ToPath::Fn(Text),
			);
		}
	}

	None
}

use std::path::PathBuf;

use serde_json::Value;
