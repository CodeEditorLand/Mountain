//! # LibraryMountain::RPC::Service::Terminals::Missing: missing-provider error

impl Struct {

	/// Error returned when an operation runs without a provider.
	pub(in super::super) fn Missing() -> Error_Common::Enum {
		Error_Common::Enum::Unknown {
			Description:"RPC::Terminals: no terminal provider attached"
				.to_string(),
		}
	}
}

use Common::Error::Common as Error_Common;

use super::super::Struct;
