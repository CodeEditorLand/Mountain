//! # LibraryMountain::RPC::Service::Windows::Struct::ImplDefault: window handle `Default`

use super::super::Struct;

impl Default for Struct {
	/// Creates a new window-management service handle through `Struct::new`.
	fn default() -> Self { Self::new() }
}
