//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Serializer: notebook serializer selection, normalization and encoding helpers
//!
//! ## Contract
//!
//! - `SerializerFor::Fn(&NotebookState, &str, &str) -> Option<(String,
//!   String)>`: resolves the registered serializer handle for a view type/URI.
//! - `SerializerCellOf::Fn(&Value) -> Value`: maps a stored cell to the
//!   ext-host `NotebookCellData` DTO shape.
//! - `NormalizeNotebookData::Fn(&Value) -> Value` and
//!   `NormalizeOutputItem::Fn(&Value) -> Value`: normalize serializer output
//!   items to canonical base64 `valueBytes`.
//! - `PatternMatches::Fn(&Value, &str) -> bool`: matches a filename pattern.
//! - `BytesOf::Fn(&Value) -> Option<Vec<u8>>` and `Base64Of::Fn(&Value) ->
//!   Option<String>`: decode buffer-shaped values and encode canonical base64.
//!
//! ## Limits
//!
//! - Pure formatting/selection helpers; no state is stored here.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Serializer resolver.
#[path = "Serializer/SerializerFor.rs"]
pub mod SerializerFor;

/// Serializer cell DTO mapper.
#[path = "Serializer/SerializerCellOf.rs"]
pub mod SerializerCellOf;

/// Notebook data normalizer.
#[path = "Serializer/NormalizeNotebookData.rs"]
pub mod NormalizeNotebookData;

/// Output item normalizer.
#[path = "Serializer/NormalizeOutputItem.rs"]
pub mod NormalizeOutputItem;

/// Filename-pattern matcher.
#[path = "Serializer/PatternMatches.rs"]
pub mod PatternMatches;

/// Buffer-shaped value decoder.
#[path = "Serializer/BytesOf.rs"]
pub mod BytesOf;

/// Canonical base64 encoder.
#[path = "Serializer/Base64Of.rs"]
pub mod Base64Of;
