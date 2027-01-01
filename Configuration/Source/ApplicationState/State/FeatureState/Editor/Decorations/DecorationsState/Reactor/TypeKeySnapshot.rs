//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::TypeKeySnapshot: immutable known-type-key snapshot
//!
//! ## Contract
//!
//! - `ReactorTypeKeySnapshot`: set of registered decoration type keys.
//! - Every published snapshot is a fresh set, so a reader's snapshot never
//!   changes after it was taken.

/// Immutable set of registered decoration type keys.
pub type ReactorTypeKeySnapshot = bbtree::unsync::BBTreeSet<String>;
