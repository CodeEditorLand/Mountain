//! # Mountain::IPC::WindServiceHandlers::Extension::ExtensionGetManifest: `extensions:getManifest` handler
//!
//! ## Contract
//!
//! - `Fn(Args) -> Result<Value, String>`: reads the full manifest from the VSIX
//!   at `Args[0]` (a path string or an object with `fsPath`/`path`) without
//!   installing it.
//! - Refuses a missing path with `"extensions:getManifest: missing VSIX path
//!   argument"` and read failures with `"extensions:getManifest failed: ..."`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not verify the archive or install anything.

use serde_json::Value;

use crate::dev_log;

/// Reads the full manifest from the VSIX path named by `Args[0]`.
///
/// # Errors
///
/// Returns an error string when the path argument is missing or the manifest
/// cannot be read.
pub async fn Fn(Args:Vec<Value>) -> Result<Value, String> {

	let VsixPath = match Args.first() {
		Some(Value::String(Path)) => Path.clone(),

		Some(Obj) => {
			M!(Alias_Owned(Obj, "fsPath", "path", ""))
		},

		None => String::new(),
	};

	dev_log!("extensions", "extensions:getManifest vsix={}", VsixPath);

	if VsixPath.is_empty() {
		return Err(
			"extensions:getManifest: missing VSIX path argument".to_string()
		);
	}

	let Path = std::path::PathBuf::from(&VsixPath);

	match crate::ExtensionManagement::VsixInstaller::ReadFullManifest(&Path) {
		Ok(Manifest) => Ok(Manifest),

		Err(Error) => {
			dev_log!(
				"extensions",

				"warn: [ExtensionGetManifest] extensions:getManifest failed \
				 for '{}': {}",
				VsixPath,

				Error
			);

			Err(format!("extensions:getManifest failed: {}", Error))
		},
	}
}
