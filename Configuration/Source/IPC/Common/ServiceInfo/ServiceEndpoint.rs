//! # Mountain::IPC::Common::ServiceInfo::ServiceEndpoint
//!
//! ## What this is
//!
//! Network endpoint metadata: `Protocol`, `Address`, `Port` and optional
//! `Path`; `new` builds a TCP endpoint, `NewUnix` the UDS-only one
//! (`protocol: "unix"`, `port: 0`).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub Protocol:String,

	pub Address:String,

	pub Port:u16,

	pub Path:Option<String>,
}

impl Struct {
	pub fn new(
		Protocol:impl Into<String>,

		Address:impl Into<String>,

		Port:u16,
	) -> Self {
		Self {
			Protocol:Protocol.into(),

			Address:Address.into(),

			Port,

			Path:None,
		}
	}

	pub fn NewUnix(Path:impl Into<String>) -> Self {
		Self {
			Protocol:"unix".to_string(),

			Address:String::new(),

			Port:0,

			Path:Some(Path.into()),
		}
	}
}
