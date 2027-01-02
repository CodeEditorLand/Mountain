//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Table::Lease: one stored GitHub client lease

/// One stored GitHub client lease.
#[derive(Clone)]
pub(in crate::IPC::WindServiceHandlers::GitHub) struct Struct {
	/// The resolved authorization context for an account lease, `None`
	/// anonymous.
	pub(in crate::IPC::WindServiceHandlers::GitHub) Authorization: Option<Value>,

	/// The session access token (empty for an anonymous lease).
	pub(in crate::IPC::WindServiceHandlers::GitHub) Token: String,

	/// The normalized REST API base URI.
	pub(in crate::IPC::WindServiceHandlers::GitHub) ApiBaseUri: String,

	/// The normalized GraphQL endpoint URI.
	pub(in crate::IPC::WindServiceHandlers::GitHub) GraphQlUri: String,

	/// The raw-content base URI, when the endpoint set names one.
	pub(in crate::IPC::WindServiceHandlers::GitHub) RawBaseUri: Option<String>,
}

use serde_json::Value;
