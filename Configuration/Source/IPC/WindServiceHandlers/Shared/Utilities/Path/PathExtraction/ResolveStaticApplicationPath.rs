//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::ResolveStaticApplicationPath: remap /Static onto the Sky Target directory

/// Maps paths starting with `/Static/Application/` (and any other
/// `/Static/...` asset, e.g. `/Static/node_modules/...` from
/// `importAMDNodeModule`, `/Static/Bundled/...`) to the real Sky Target
/// directory. Also accepts the leading-slash-less form: the WASM loader
/// (`vscode-oniguruma` -> `onig.wasm`) resolves asset URLs relative to the
/// current document, which strips the leading slash before the path reaches
/// `file:read`; without this branch `tokio::fs::read` would receive a relative
/// path and fail with ENOENT.
pub(super) fn Fn(Path:&str) -> String {

	// Other `/Static/...` assets live under the Sky Target's `Static/`
	// directory beside `Static/Application`.
	if Path.starts_with("/Static/") || Path.starts_with("Static/") {
		if let Some(Root) = get_static_application_root() {
			let Resolved = if Path.starts_with('/') {
				format!("{}{}", Root, Path)
			} else {
				format!("{}/{}", Root, Path)
			};

			dev_log!("vfs", "resolve_static: {} -> {}", Path, Resolved);

			return Resolved;
		}

		return Path.to_string();
	}

	let Normalized = if Path.starts_with("/Static/Application/")

		|| Path == "/Static/Application"
	{
		Path.to_string()
	} else if Path.starts_with("Static/Application/")

		|| Path == "Static/Application"
	{
		format!("/{}", Path)
	} else {
		return Path.to_string();
	};

	match get_static_application_root() {
		Some(Root) => {
			let Resolved = format!(
				"{}/Static/Application{}",

				Root,

				Normalized.strip_prefix("/Static/Application").unwrap_or("")
			);

			dev_log!("vfs", "resolve_static: {} -> {}", Path, Resolved);

			Resolved
		},

		None => Path.to_string(),
	}
}

use crate::dev_log;

use super::super::ApplicationRoot::Get::Fn as get_static_application_root;
