//! # LibraryMountain::IPC::ReactorConformance::Providers::Support::Invocation::Protocol: protocol invocation fixture
//!
//! ## Contract
//!
//! - `Fn(Protocol, Method)` builds a `ProtocolInvocation` for sidecar
//!   `cocoon-main`, JSON arguments `["github"]` and no request id.
//!
//! ## Limits
//!
//! - Fixed fixture values only; checks override request ids and arguments where
//!   needed.

/// Builds one protocol invocation for a catalogued protocol/method pair.
pub fn Fn(Protocol: &str, Method: &str) -> ProtocolInvocation {
	ProtocolInvocation {
		protocol: Protocol.to_string(),

		method: Method.to_string(),

		sidecar: "cocoon-main".to_string(),

		arguments: json!(["github"]),

		request_id: None,
	}
}

use serde_json::json;

use crate::Environment::Language::ReactorProviders::Proactor::Invocation::ProtocolInvocation;
