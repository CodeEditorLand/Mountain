//! # LibraryMountain::Environment::Workspace::RemoteAuthority::Authority: remote authority reader

/// The remote authority from `VSCODE_REMOTE_NAME`, or `None` when not remote.
pub fn Fn() -> Option<String> {

	Hosted::Environment::Read::String("VSCODE_REMOTE_NAME")
		.map(|Value| Value.trim().to_string())
		.filter(|Value| !Value.is_empty())
}
