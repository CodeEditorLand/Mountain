//! # LibraryMountain::RPC::Service::Terminals::ImplDefault: terminal handle `Default`

use super::super::Struct;

impl Default for Struct {
	/// Creates a new terminal service handle through `Struct::new`.
	fn default() -> Self { Self::new() }
}
