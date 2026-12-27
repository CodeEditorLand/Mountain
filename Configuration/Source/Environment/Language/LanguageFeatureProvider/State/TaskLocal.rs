//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::State::TaskLocal: leaf

tokio::task_local! {
	/// Cancellation request identifier from the `$provide*` wire token for the
	/// provider forward currently running on this task. `None` when the wire
	/// carried no token.
	pub(crate) static ForwardRequestIdentifier: Option<String>;
}
