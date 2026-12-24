//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::Arguments: argument and URI helpers
//!
//! ## Contract
//!
//! - `KeyText::Fn(&Value) -> String`: reads a handle-ish value (string,
//!   number, boolean or `{ external/value/path/fsPath/id/handle }`) into its
//!   string form.
//! - `KeyAt::Fn(&Value, usize) -> String`: reads the positional argument at
//!   `Index` as text through `KeyText::Fn`.
//! - `ValueAt::Fn(&Value, usize) -> Value`: reads the positional argument at
//!   `Index` as an owned value (`null` when absent).
//! - `ArgAt::Fn(&Value, usize, &str) -> Value`: reads a positional or named
//!   argument from the effect parameters (`null` when absent).
//! - `ResolveEditorURI::Fn(&ApplicationRunTime, &str) -> String`: resolves an
//!   editor id to a URI through the notebook and text editor registries,
//!   falling back to the id itself when it already looks like a URI.
//!
//! ## Limits
//!
//! - The helpers are pure readers; they hold no state and never emit.
//! - `ResolveEditorURI::Fn` returns an empty string when the id is empty or
//!   cannot be resolved to a URI-shaped value.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Handle-ish value reader.
#[path = "Arguments/KeyText.rs"]
pub mod KeyText;

/// Positional text reader.
#[path = "Arguments/KeyAt.rs"]
pub mod KeyAt;

/// Positional value reader.
#[path = "Arguments/ValueAt.rs"]
pub mod ValueAt;

/// Positional or named argument reader.
#[path = "Arguments/ArgAt.rs"]
pub mod ArgAt;

/// Editor id to URI resolver.
#[path = "Arguments/ResolveEditorURI.rs"]
pub mod ResolveEditorURI;
