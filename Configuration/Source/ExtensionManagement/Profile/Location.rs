//! # LibraryMountain::ExtensionManagement::Profile::Location: profile extensions manifest path
//!
//! ## Contract
//!
//! - `Fn(<ProfileLocation>) -> Option<PathBuf>`: resolves the profile's
//!   extensions manifest path from its wire `profileLocation` (the workbench's
//!   `profile.extensionsResource`). Accepts the plain path, `{ fsPath }`,
//!   `{ path }` (remapping `/User/...` onto the user data base and the
//!   Windows drive prefix) through the shared `PathExtraction`, and a
//!   `vscode-userdata:`/`file:` URI object whose `path` names the manifest.
//!   `None` for an absent/empty/malformed location.
//! - `MUST` every profile's manifest path end in `extensions.json`; the
//!   upstream `toUserDataProfile` derives it as `joinPath(location,
//!   'extensions.json')` and the default profile's from the shared user
//!   extensions root.
//!
//! ## Limits
//!
//! - Pure path handling; does not create the directory or verify the profile.
//! - A URI object without a usable `path`/`fsPath` resolves to `None`.

/// Resolves the profile extensions manifest path from its wire location.
pub(in crate::ExtensionManagement::Profile) fn Fn(
	ProfileLocation:&Value,
) -> Option<PathBuf> {
	let Path = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn(
		ProfileLocation,
	)
	.ok()?;

	if Path.is_empty() {
		return None;
	}

	Some(PathBuf::from(Path))
}

use std::path::PathBuf;

use serde_json::Value;
