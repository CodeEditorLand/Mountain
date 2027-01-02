//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceEndpoint::New: build an endpoint with no `Path`

impl ServiceInfoServiceEndpoint {
	/// Build an endpoint with no `Path`.
	pub fn new(
		Protocol: impl Into<String>,

		Address: impl Into<String>,

		Port: u16,
	) -> Self {
		Self {
			Address: Address.into(),

			Path: None,

			Port,

			Protocol: Protocol.into(),
		}
	}
}

use super::*;
