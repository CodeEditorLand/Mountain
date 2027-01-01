//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoChange::Kind: memento change kind

/// Kind of memento value change carried by an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MementoChangeKindEnum {

	/// A key was written, including keys written by a whole-map replacement.
	Set,

	/// A key was removed, including keys dropped by a whole-map replacement.
	Clear,

	/// Every key in the scope was cleared; `Event::Key` is `None`.
	ClearAll,
}
