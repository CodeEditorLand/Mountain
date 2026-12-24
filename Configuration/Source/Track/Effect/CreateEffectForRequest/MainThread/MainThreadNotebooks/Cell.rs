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
pub mod NotebookCellDtoOf;

/// Cell URI builder.
pub mod CellUriOf;

/// Cell source line splitter.
pub mod SourceLinesOf;

/// URI components parser.
pub mod UriComponentsOfText;

/// Cell handle index lookup.
pub mod CellIndexForHandle;
