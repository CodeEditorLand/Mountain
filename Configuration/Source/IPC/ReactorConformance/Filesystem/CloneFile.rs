//! # LibraryMountain::IPC::ReactorConformance::Filesystem::CloneFile: `file:cloneFile` detached-path cases
//!
//! ## Contract
//!
//! - Delegates to `Relocate::Copy_Cases` in the `cloneFile` fixture
//!   subdirectory: byte copy, missing parent creation, overwrite, URI object
//!   input, missing source, blocked target parent, missing arguments and
//!   malformed path.
//!
//! ## Limits
//!
//! - Native `FileCloneNative::Fn` needs an `ApplicationRunTime`; cases encode
//!   the documented native contract.

/// Builds every `file:cloneFile` detached-path check.
pub(super) async fn Cases(Dir: &TempDirectory, Wire: &str) -> Vec<Check> {
	Relocate::Copy_Cases(Dir, Wire, "cloneFile").await
}

use Reactor::Conformance::Check::Check;

use super::{super::Runtime::TempDirectory, Relocate};
