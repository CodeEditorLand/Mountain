//! # LibraryMountain::RPC::Service::Terminals::Missing: missing-provider error

impl ServiceTerminalsRow {

	/// Error returned when an operation runs without a provider.
	pub(in super::super) fn Missing() -> Error_Common::ErrorCommon {
		Error_Common::ErrorCommon::Unknown {
			Description:"RPC::Terminals: no terminal provider attached"
				.to_string(),
		}
	}
}

use Common::Error::Common as Error_Common;

use super::super::ServiceTerminalsRow;
