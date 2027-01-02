//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Credential::AuthorizationRequest: one authorization context read from a `githubCredentials` or `acquireClient` call

/// One authorization context read from a `githubCredentials` or `acquireClient`
/// call.
pub(in crate::IPC::WindServiceHandlers::GitHub) struct Struct {
	pub(in crate::IPC::WindServiceHandlers::GitHub) ProviderID: String,

	pub(in crate::IPC::WindServiceHandlers::GitHub) SessionID: String,

	pub(in crate::IPC::WindServiceHandlers::GitHub) AccountID: Option<String>,

	pub(in crate::IPC::WindServiceHandlers::GitHub) Scopes: Vec<String>,

	pub(in crate::IPC::WindServiceHandlers::GitHub) AuthorizationServer: Option<String>,
}
