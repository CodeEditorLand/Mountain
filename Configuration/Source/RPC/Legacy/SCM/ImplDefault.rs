//! # LibraryMountain::RPC::Legacy::SCM::ImplDefault: SCM handle `Default`

use super::Struct;

impl Default for Struct {
	/// Returns an SCM handle.
	fn default() -> Self { Self::new() }
}
