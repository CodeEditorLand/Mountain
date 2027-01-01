//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors: editor, tab and inset helpers
//!
//! ## Contract
//!
//! - Declares the live editor-family helper leaves: `TryInsertSnippet`,
//!   `SnippetContext`, `Arguments` and `Snippet`.
//! - Every editor/tab/inset wire method was refused by the generated MainThread
//!   ownership gate (`MountainForward=false`, stock renderer owns the wire
//!   method); the refused `Matches`/`CreateEffect` leaves and their
//!   EffectClaims rows were deleted. The helper leaves remain for snippet
//!   expansion and argument/URI resolution used by the editor-operation
//!   consumers.
//!
//! ## Limits
//!
//! - This router holds no logic; the helper leaves own snippet expansion and
//!   argument/URI helpers. The stock renderer owns the MainThread editor flow.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Snippet insertion (`tryInsertSnippet`) effect helpers.
#[path = "MainThreadEditors/TryInsertSnippet.rs"]
pub mod TryInsertSnippet;

/// Document context used by snippet variables.
#[path = "MainThreadEditors/SnippetContext.rs"]
pub mod SnippetContext;

/// Argument, editor-id and URI helpers.
#[path = "MainThreadEditors/Arguments.rs"]
pub mod Arguments;

/// Snippet text expansion and range helpers.
#[path = "MainThreadEditors/Snippet.rs"]
pub mod Snippet;
