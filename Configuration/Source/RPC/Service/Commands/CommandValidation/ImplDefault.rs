//! # LibraryMountain::RPC::Service::Commands::CommandValidation::ImplDefault: validation handle `Default`

use super::Struct;

impl Default for Struct {
	/// Returns a validation handle.
	fn default() -> Self { Self::new() }
}
