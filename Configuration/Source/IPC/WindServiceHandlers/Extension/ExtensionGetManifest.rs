//! # Mountain::IPC::WindServiceHandlers::Extension::ExtensionGetManifest
//!
//! ## What this is
//!
//! Wire method `extensions:getManifest`: reads the full manifest out of a VSIX
//! archive on disk with no install side effects, for the "Install from VSIX"
//! preview and the extension-details page; accepts a bare path string or a
//! serialised URI object (`fsPath`/`path`).
//!
//! ## What it refuses
//!
//! - A missing path: `"extensions:getManifest: missing VSIX path argument"`;
//!   read failures: `"extensions:getManifest failed: …"`.

use serde_json::Value;

use crate::dev_log;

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
