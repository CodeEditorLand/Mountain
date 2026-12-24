//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::NormalizeURIPath: percent-decode and remap URI paths
//!

use super::{
	PercentDecode::Fn as PercentDecode,
	ResolveStaticApplicationPath::Fn as ResolveStaticApplicationPath,
	ResolveUserdataPath::Fn as ResolveUserdataPath,
};

/// Percent-decodes, remaps userdata/static prefixes and normalises Windows
/// drive paths.
pub(super) fn Fn(Path:&str) -> String {
	let Decoded = PercentDecode(Path);

	let Resolved = ResolveUserdataPath(&Decoded);

	let Resolved = ResolveStaticApplicationPath(&Resolved);

	#[cfg(target_os = "windows")]
	{
		let Trimmed = if Resolved.len() >= 3
			&& Resolved.starts_with('/')
			&& Resolved.as_bytes().get(2) == Some(&b':')
		{
			Resolved[1..].to_string()
		} else {
			Resolved
		};

		Trimmed.replace('/', "\\")
	}

	#[cfg(not(target_os = "windows"))]
	{
		Resolved
	}
}
