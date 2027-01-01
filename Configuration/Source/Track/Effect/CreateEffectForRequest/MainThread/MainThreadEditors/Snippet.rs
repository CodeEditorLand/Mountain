//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::Snippet: snippet expansion and range helpers
//!
//! ## Contract
//!
//! - `ReadSnippetUntil::Fn(&[char], usize, char) -> (String, usize)`: reads
//!   snippet text until `Terminator`, honoring backslash escapes and (for `}`)
//!   one level of nested braces; returns the text and the index after the
//!   terminator.
//! - `ExpandSnippetVariable::Fn(&str,
//!   &SnippetContext::MainThreadEditorsSnippetContext) -> Option<String>`:
//!   expands a snippet variable by name, or `None` when the variable is not
//!   known or its context is unavailable.
//! - `ExpandSnippetBraced::Fn(&[char], usize,
//!   &SnippetContext::MainThreadEditorsSnippetContext) -> (String, usize)`:
//!   expands the braced body of `${...}` starting after the opening brace.
//!   Choices honor backslash-escaped commas/pipes; transforms
//!   `${name/regex/format/options}` run through `ReadTransform::Fn` and
//!   `TransformSnippet::Fn` on the variable's value.
//! - `ExpandSnippet::Fn(&str, &SnippetContext::MainThreadEditorsSnippetContext)
//!   -> String`: expands a snippet string into plain text. Placeholders become
//!   their default text, choices their first option (with escaped `,`/`|`/`\`
//!   honored), known variables their value, variable transforms applied to that
//!   value, and unknown braced variables empty text. Escaped characters are
//!   emitted literally.
//! - `SnippetPositionOf::Fn(&Value, &str, &str) -> Option<i64>`: reads one
//!   line/column field: a 1-based `Name` on the range or a 0-based `Pointer`
//!   path that is converted to 1-based.
//! - `SnippetRangeOf::Fn(&Value) -> Option<Value>`: reads one 1-based range
//!   from a snippet range or a stored selection.
//!
//! ## Limits
//!
//! - Expansion is textual, not a snippet session: no tabstop navigation or
//!   final-cursor placement. Transforms support capture references, case
//!   modifiers and conditionals; placeholder transforms (a numeric name with no
//!   default value) run against empty text because placeholders have no session
//!   value. Transforms with an invalid regex leave the variable value
//!   unchanged.
//! - Selection/clipboard and language comment variables expand to empty text
//!   because the request carries no selection/clipboard or language context.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Snippet text reader.
#[path = "Snippet/ReadSnippetUntil.rs"]
pub mod ReadSnippetUntil;

/// Snippet variable expansion.
#[path = "Snippet/ExpandSnippetVariable.rs"]
pub mod ExpandSnippetVariable;

/// Braced snippet placeholder expansion.
#[path = "Snippet/ExpandSnippetBraced.rs"]
pub mod ExpandSnippetBraced;

/// Snippet text expansion.
#[path = "Snippet/ExpandSnippet.rs"]
pub mod ExpandSnippet;

/// Snippet transform syntax reader.
#[path = "Snippet/ReadTransform.rs"]
pub mod ReadTransform;

/// Snippet variable transform application.
#[path = "Snippet/TransformSnippet.rs"]
pub mod TransformSnippet;

/// Snippet position reader.
#[path = "Snippet/SnippetPositionOf.rs"]
pub mod SnippetPositionOf;

/// Snippet range reader.
#[path = "Snippet/SnippetRangeOf.rs"]
pub mod SnippetRangeOf;
