//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionGetManifest: `extensions:getManifest` handler
//!
//! ## Contract
//!
//! - `Fn(Args) -> Result<Value, String>`: reads the full manifest from the VSIX
//!   at `Args[0]` (a path string or an object with `external`/`fsPath`/`path`)
//!   without installing it; the shared `PathExtraction::Fn::Fn` decodes a
//!   `file://` URI or Windows `/C:/...` URI path to a native path first.
//! - Refuses a missing path with `"extensions:getManifest: missing VSIX path
//!   argument"` and read failures with `"extensions:getManifest failed: ..."`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not verify the archive or install anything.

/// Reads the full manifest from the VSIX path named by `Args[0]`.
///
/// # Errors
///
/// Returns an error string when the path argument is missing or the manifest
/// cannot be read.
pub async fn Fn(Args:Vec<Value>) -> Result<Value, String> {

	let VSIXPath = Args
		.first()
		.and_then(|Each| {
			crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn(Each)
				.ok()
		})
		.unwrap_or_default();

	dev_log!("extensions", "extensions:getManifest vsix={}", VSIXPath);

	if VSIXPath.is_empty() {
		return Err(
			"extensions:getManifest: missing VSIX path argument".to_string()
		);
	}

	let Path = std::path::PathBuf::from(&VSIXPath);

	match crate::ExtensionManagement::VSIXInstaller::Archive::Read::ReadFullManifest::Fn(&Path) {
		Ok(Manifest) => Ok(Manifest),

		Err(Error) => {
			dev_log!(
				"extensions",

				"warn: [ExtensionGetManifest] extensions:getManifest failed \
				 for '{}': {}",
				VSIXPath,

				Error
			);

			Err(format!("extensions:getManifest failed: {}", Error))
		},
	}
}

use serde_json::Value;

use crate::dev_log;
