//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Cell: notebook cell DTO, URI and handle helpers
//!
//! ## Contract
//!
//! - `NotebookCellDtoOf::Fn(&Value, usize, &Value, &str) -> Value`: maps a
//!   stored cell into the ext-host `NotebookCellDto` shape.
//! - `CellUriOf::Fn(&Value, &Value, &str, usize) -> Value`: builds one cell's
//!   `UriComponents`, preferring its stored URI and synthesizing otherwise.
//! - `SourceLinesOf::Fn(&Value) -> Vec<String>`: splits a cell source into
//!   lines.
//! - `UriComponentsOfText::Fn(&str) -> Value`: parses a URI string into
//!   `UriComponents`.
//! - `CellIndexForHandle::Fn(&[Value], &str) -> Option<usize>`: finds the
//!   stored cell index addressed by a cell handle.
//!
//! ## Limits
//!
//! - Pure mapping/parsing helpers; no state is stored here.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Cell DTO mapper.
#[path = "Cell/NotebookCellDtoOf.rs"]
pub mod NotebookCellDtoOf;

/// Cell URI builder.
#[path = "Cell/CellUriOf.rs"]
pub mod CellUriOf;

/// Cell source line splitter.
#[path = "Cell/SourceLinesOf.rs"]
pub mod SourceLinesOf;

/// URI components parser.
#[path = "Cell/UriComponentsOfText.rs"]
pub mod UriComponentsOfText;

/// Cell handle index lookup.
#[path = "Cell/CellIndexForHandle.rs"]
pub mod CellIndexForHandle;
