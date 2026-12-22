//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceEndpoint
//!
//! ## Contract
//!
//! - `Struct`: network endpoint metadata holding `Protocol`, `Address`, `Port`
//!   and an optional `Path`.
//! - `new(<Protocol>, <Address>, <Port>) -> Self`: builds an endpoint with
//!   `Path: None`; `Protocol` is stored as given.
//! - `NewUnix(<Path>) -> Self`: builds a UDS endpoint with `Protocol: "unix"`,
//!   `Port: 0`, an empty `Address` and `Path: Some(<Path>)`.
//!
//! ## Limits
//!
//! - `new` does not validate `Protocol`; any string is stored.

use serde::{Deserialize, Serialize};

/// One network endpoint.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {

	/// Protocol name, for example `"tcp"` or `"unix"`.
	pub Protocol:String,

	/// Host address or socket address.
	pub Address:String,

	/// TCP or UDP port; `0` for a UDS endpoint.
	pub Port:u16,

	/// Optional Unix domain socket path.
	pub Path:Option<String>,
}

impl Struct {

	/// Build an endpoint with no `Path`.
	pub fn new(
		Protocol:impl Into<String>,

		Address:impl Into<String>,

		Port:u16,
	) -> Self {
		Self {
			Address:Address.into(),

			Path:None,

			Port,

			Protocol:Protocol.into(),
		}
	}

	/// Build a Unix domain socket endpoint (`Protocol: "unix"`, `Port: 0`).
	pub fn NewUnix(Path:impl Into<String>) -> Self {
		Self {
			Address:String::new(),

			Path:Some(Path.into()),

			Port:0,

			Protocol:"unix".to_string(),
		}
	}
}
