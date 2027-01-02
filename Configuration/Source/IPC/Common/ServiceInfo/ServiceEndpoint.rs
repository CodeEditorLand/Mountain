//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceEndpoint: one network endpoint
//!
//! ## Contract
//!
//! - `ServiceInfoServiceEndpoint`: network endpoint metadata holding
//!   `Protocol`, `Address`, `Port` and an optional `Path`.
//! - `new(<Protocol>, <Address>, <Port>) -> Self`: builds an endpoint with
//!   `Path: None`; `Protocol` is stored as given.
//! - `NewUnix(<Path>) -> Self`: builds a UDS endpoint with `Protocol: "unix"`,
//!   `Port: 0`, an empty `Address` and `Path: Some(<Path>)`.
//!
//! ## Limits
//!
//! - `new` does not validate `Protocol`; any string is stored.

pub mod New;

pub mod NewUnix;

/// One network endpoint.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceInfoServiceEndpoint {
	/// Protocol name, for example `"tcp"` or `"unix"`.
	pub Protocol: String,

	/// Host address or socket address.
	pub Address: String,

	/// TCP or UDP port; `0` for a UDS endpoint.
	pub Port: u16,

	/// Optional Unix domain socket path.
	pub Path: Option<String>,
}

use serde::{Deserialize, Serialize};
