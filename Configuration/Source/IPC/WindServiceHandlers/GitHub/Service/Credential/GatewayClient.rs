//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Credential::GatewayClient: one resolved account credential

/// One resolved account credential.
pub(in crate::IPC::WindServiceHandlers::GitHub) struct Struct {
	pub(in crate::IPC::WindServiceHandlers::GitHub) Authorization: Value,

	pub(in crate::IPC::WindServiceHandlers::GitHub) Token: String,

	pub(in crate::IPC::WindServiceHandlers::GitHub) ApiBaseUri: String,

	pub(in crate::IPC::WindServiceHandlers::GitHub) GraphQlUri: String,

	pub(in crate::IPC::WindServiceHandlers::GitHub) RawBaseUri: Option<String>,
}

use serde_json::Value;
