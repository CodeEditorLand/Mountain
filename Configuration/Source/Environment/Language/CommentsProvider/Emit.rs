//! # LibraryMountain::Environment::Language::CommentsProvider::Emit: emit leaves
//!
//! ## Contract
//!
//! - Declares the `Emit` leaves under the `Threads` and `Events` categories:
//!   `EmitCommentsChanged`, `CommentsSnapshot`, `SendProvideCommentingRanges`,
//!   `SendCreateCommentThreadTemplate`, `SendUpdateCommentThreadTemplate`,
//!   `SendUpdateCommentThread`, `SendDeleteCommentThread`,
//!   `SendSetActiveComment` and `SendToggleReaction`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one item.
//!
//! ## Categories
//!
//! - `Threads` groups the comment-thread senders: `SendProvideCommentingRanges`,
//!   `SendCreateCommentThreadTemplate`, `SendUpdateCommentThreadTemplate`,
//!   `SendUpdateCommentThread`, `SendDeleteCommentThread` and
//!   `SendSetActiveComment`.
//! - `Events` groups the reaction and snapshot events: `SendToggleReaction`,
//!   `EmitCommentsChanged` and `CommentsSnapshot`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Emit::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Threads;

pub mod Events;

pub use Threads::*;

pub use Events::*;
