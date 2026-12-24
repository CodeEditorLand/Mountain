//! # LibraryMountain::RPC::Legacy::Processes::ImplDefault: child-process handle `Default`

use super::Struct;

impl Default for Struct {
	/// Returns a child-process handle.
	fn default() -> Self { Self::new() }
}
