//! # LibraryMountain::IPC::ReactorConformance::Filesystem::Rename: `file:rename` detached-path cases
//!
//! ## Contract
//!
//! - Delegates to `Relocate::Rename_Cases` in the `rename` fixture
//!   subdirectory: file and directory moves, URI object input, missing source,
//!   missing target parent, missing arguments and malformed path.
//!
//! ## Limits
//!
//! - Native `FileRenameNative::Fn` needs an `ApplicationRunTime`; cases encode
//!   the documented native contract.

/// Builds every `file:rename` detached-path check.
pub(super) async fn Cases(Dir: &TempDirectory, Wire: &str) -> Vec<Check> {
	Relocate::Rename_Cases(Dir, Wire, "rename").await
}

use Reactor::Conformance::Check::Check;

use super::{super::Runtime::TempDirectory, Relocate};
