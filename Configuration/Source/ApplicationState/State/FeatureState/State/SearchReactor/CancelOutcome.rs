//! # LibraryMountain::ApplicationState::State::FeatureState::State::SearchReactor::CancelOutcome: what a cancel found

/// Outcome of one `search:cancel` request handled by the search reactor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CancelOutcome {
	/// Whether a cooperative cancellation flag was registered and flipped.
	pub FlagFound: bool,

	/// Whether an active task abort handle was registered, removed and
	/// aborted.
	pub AbortFound: bool,
}
