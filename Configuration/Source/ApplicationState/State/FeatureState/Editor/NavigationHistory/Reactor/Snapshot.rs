//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::Snapshot: Snapshot

/// Immutable snapshot of the navigation-history aggregate.
///
/// The actor replaces the whole snapshot on every write; readers borrow the
/// latest published `Arc<Struct>` and clone only the stack they return.
#[derive(Clone)]
pub struct ReactorSnapshotRowType {
	/// The ordered list of visited URIs (oldest first).
	pub(crate) Stack: Vec<String>,

	/// Current position in the stack (0-based). Points to the active entry.
	pub(crate) Index: usize,
}

impl ReactorSnapshotRowType {
	/// Empty navigation history: no entries and cursor zero.
	pub fn new() -> Self { Self { Stack: Vec::new(), Index: 0 } }
}
