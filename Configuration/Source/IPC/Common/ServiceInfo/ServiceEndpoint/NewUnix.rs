//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceEndpoint::NewUnix: build a Unix domain socket endpoint (`Protocol: "unix"`, `Port: 0`)

impl ServiceInfoServiceEndpoint {
	/// Build a Unix domain socket endpoint (`Protocol: "unix"`, `Port: 0`).
	pub fn NewUnix(Path: impl Into<String>) -> Self {
		Self {
			Address: String::new(),

			Path: Some(Path.into()),

			Port: 0,

			Protocol: "unix".to_string(),
		}
	}
}

use super::*;
