//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::EntrySnapshot: immutable decoration snapshot
//!
//! ## Contract
//!
//! - `ReactorEntrySnapshot`: ordered map from document URI to its JSON
//!   decoration value.
//! - Keys stay in ascending URI order, matching the default `BBTreeMap`
//!   ordering; `GetAll` collects them into a `BBTreeMap`.
//! - Every published snapshot is a fresh map, so a reader's snapshot never
//!   changes after it was taken.

/// Immutable decoration entries snapshot keyed by document URI.
pub type ReactorEntrySnapshot =
	bbtree::unsync::BBTreeMap<String, serde_json::Value>;
