//! # LibraryMountain::Binary::Build::Builder::Scheme::VSCodeFileSchemeHandlerInner::PosixAbsoluteRoots: absolute root prefixes
//!
//! ## Contract
//!
//! - `Const`: the POSIX absolute-path roots a `vscode-file://vscode-app/`
//!   request can carry after the authority split.
//!
//! ## Limits
//!
//! - Fixed list; Windows drive paths are detected separately.

/// The POSIX absolute-path roots a `vscode-file://vscode-app/` request can
/// carry after the authority split (the leading `/` is part of the URI
/// authority separator, not the path).
pub(super) const Const:&[&str] = &[
	"Volumes/",

	"Users/",

	"Library/",

	"System/",

	"Applications/",

	"private/",

	"tmp/",

	"var/",

	"etc/",

	"opt/",

	"home/",

	"usr/",

	"srv/",

	"mnt/",

	"root/",
];
