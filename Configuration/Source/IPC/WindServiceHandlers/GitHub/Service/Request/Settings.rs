//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Request::Settings: one HTTP send configuration

/// One HTTP send configuration.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) struct Struct {
	pub(in crate::IPC::WindServiceHandlers::GitHub::Service) Url: String,

	pub(in crate::IPC::WindServiceHandlers::GitHub::Service) Method: String,

	pub(in crate::IPC::WindServiceHandlers::GitHub::Service) Token: Option<String>,

	pub(in crate::IPC::WindServiceHandlers::GitHub::Service) Accept: Option<String>,

	pub(in crate::IPC::WindServiceHandlers::GitHub::Service) Body: Option<String>,

	pub(in crate::IPC::WindServiceHandlers::GitHub::Service) Deadline: Option<f64>,

	pub(in crate::IPC::WindServiceHandlers::GitHub::Service) OmitBody: bool,

	pub(in crate::IPC::WindServiceHandlers::GitHub::Service) ApiBase: Option<String>,

	/// Whether the shared client follows redirects for this request.
	pub(in crate::IPC::WindServiceHandlers::GitHub::Service) FollowRedirects: bool,

	/// The upstream raw-content byte limit, when the response is size capped.
	pub(in crate::IPC::WindServiceHandlers::GitHub::Service) MaxBytes: Option<u64>,

	/// Whether the response is a GraphQL document whose `errors` array is
	/// decoded.
	pub(in crate::IPC::WindServiceHandlers::GitHub::Service) GraphQL: bool,
}
