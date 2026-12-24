//! # LibraryMountain::Environment::Language::CommentsProvider::Emit::Events: reaction and snapshot events
//!
//! Router for the reaction and snapshot events; each child owns one item.

/// SendToggleReaction.
#[path = "SendToggleReaction.rs"]
pub mod SendToggleReaction;

/// EmitCommentsChanged.
#[path = "EmitCommentsChanged.rs"]
pub mod EmitCommentsChanged;

/// CommentsSnapshot.
#[path = "CommentsSnapshot.rs"]
pub mod CommentsSnapshot;
