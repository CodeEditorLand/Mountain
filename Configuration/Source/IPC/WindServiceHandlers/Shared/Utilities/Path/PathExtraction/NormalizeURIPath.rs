//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::NormalizeURIPath: percent-decode and remap URI paths

/// Percent-decodes, remaps userdata/static prefixes and normalises Windows
/// drive paths.
pub(super) fn Fn(Path:&str) -> String {

	let Decoded = PercentDecode(Path);

	let Resolved = ResolveUserdataPath(&Decoded);

	let Resolved = ResolveStaticApplicationPath(&Resolved);

	#[cfg(target_os = "windows")]
	{
		let Trimmed = Hosted::Path::Strip_Drive_Root::Fn(&Resolved);

		Hosted::Path::Native::Fn(Trimmed).into_owned()
	}

	#[cfg(not(target_os = "windows"))]
	{
		Resolved
	}
}

use super::{
	PercentDecode::Fn as PercentDecode,
	ResolveStaticApplicationPath::Fn as ResolveStaticApplicationPath,
	ResolveUserdataPath::Fn as ResolveUserdataPath,
};
