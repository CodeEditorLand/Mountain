//! # LibraryMountain::Environment::Language::CommentsProvider::Emit::Threads: comment-thread senders
//!
//! Router for the comment-thread senders; each child owns one operation.

/// SendProvideCommentingRanges.
#[path = "SendProvideCommentingRanges.rs"]
pub mod SendProvideCommentingRanges;

/// SendCreateCommentThreadTemplate.
#[path = "SendCreateCommentThreadTemplate.rs"]
pub mod SendCreateCommentThreadTemplate;

/// SendUpdateCommentThreadTemplate.
#[path = "SendUpdateCommentThreadTemplate.rs"]
pub mod SendUpdateCommentThreadTemplate;

/// SendUpdateCommentThread.
#[path = "SendUpdateCommentThread.rs"]
pub mod SendUpdateCommentThread;

/// SendDeleteCommentThread.
#[path = "SendDeleteCommentThread.rs"]
pub mod SendDeleteCommentThread;

/// SendSetActiveComment.
#[path = "SendSetActiveComment.rs"]
pub mod SendSetActiveComment;
