//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Cell: notebook cell DTO, URI and handle helpers
//!
//! ## Contract
//!
//! - `NotebookCellDTOOf::Fn(&Value, usize, &Value, &str) -> Value`: maps a
//!   stored cell into the ext-host `NotebookCellDTO` shape.
//! - `CellURIOf::Fn(&Value, &Value, &str, usize) -> Value`: builds one cell's
//!   `URIComponents`, preferring its stored URI and synthesizing otherwise.
//! - `SourceLinesOf::Fn(&Value) -> Vec<String>`: splits a cell source into
//!   lines.
//! - `URIComponentsOfText::Fn(&str) -> Value`: parses a URI string into
//!   `URIComponents`.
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
#[path = "Cell/NotebookCellDTOOf.rs"]
pub mod NotebookCellDTOOf;

/// Cell URI builder.
#[path = "Cell/CellURIOf.rs"]
pub mod CellURIOf;

/// Cell source line splitter.
#[path = "Cell/SourceLinesOf.rs"]
pub mod SourceLinesOf;

/// URI components parser.
#[path = "Cell/URIComponentsOfText.rs"]
pub mod URIComponentsOfText;

/// Cell handle index lookup.
#[path = "Cell/CellIndexForHandle.rs"]
pub mod CellIndexForHandle;
