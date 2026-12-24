//! # LibraryMountain::RPC::Legacy::Debug::ImplDefault: DAP handle `Default`

use super::Struct;

impl Default for Struct {
	/// Returns a DAP handle.
	fn default() -> Self { Self::new() }
}
