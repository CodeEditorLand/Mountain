//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI::ShowTextDocument: show-text-document helpers
//!
//! ## Contract
//!
//! - `ShowViewColumnFromPosition::Fn(i64) -> Option<i64>`: maps the ext-host
//!   0-based `EditorGroupColumn` to Mountain's 1-based view column (`-2` =
//!   `Beside`, `-1` = active group).
//! - `ShowViewColumnOf::Fn(&Value, &Value) -> Option<i64>`: reads the view
//!   column from the normalized object, its nested `options`, or the positional
//!   options object.
//! - `ShowTextDocumentPayload::Fn(&Value) -> Value`: normalizes
//!   `Window.ShowTextDocument` parameters into the
//!   `sky://window/showTextDocument` payload.
//!
//! ## Limits
//!
//! - This router holds no logic; the leaves own the column mapping and payload
//!   normalization.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Ext-host column mapper.
#[path = "ShowTextDocument/ShowViewColumnFromPosition.rs"]
pub mod ShowViewColumnFromPosition;

/// View column reader.
#[path = "ShowTextDocument/ShowViewColumnOf.rs"]
pub mod ShowViewColumnOf;

/// Show-text-document payload normalizer.
#[path = "ShowTextDocument/ShowTextDocumentPayload.rs"]
pub mod ShowTextDocumentPayload;
