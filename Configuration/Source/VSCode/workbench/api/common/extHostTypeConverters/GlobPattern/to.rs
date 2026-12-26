//! # LibraryMountain::VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to: glob pattern extraction
//!
//! ## Contract
//!
//! - `ExtractGlobPattern::Fn(<Pattern>) -> Option<String>`: returns the glob
//!   string from a bare string, a `{pattern}` object, a `{value}` object or a
//!   `{Pattern}` object, in that order.
//! - `ExtractRelativeBase::Fn(<Pattern>) -> Option<String>`: returns `base`, or
//!   `baseUri` (a `file://` URI string decoded to a native path, or its `path`
//!   converted from URI form / `fsPath` verbatim), for a
//!   `RelativePattern`-shaped object.
//! - Refuses unrecognised shapes with `None` (mechanism: `Option` chain).
//! - `URIToPath::Fn(<Text>) -> String` and `URIPathToNative::Fn(<Text>) -> String`:
//!   convert a `file://` URI string or a VS Code `baseUri.path` value to a
//!   native path string.
//! - `Surface::Const`:
//!   `VSCode/workbench/api/common/extHostTypeConverters/GlobPattern/to`
//!   (upstream counterpart: `vs/workbench/api/common/extHostTypeConverters.ts`
//!   `GlobPattern.to` and `RelativePattern`; wire shape `IRelativePatternDTO`,
//!   type `IRelativePattern` in `vs/base/common/glob.ts`).
//!
//! ## Limits
//!
//! - Does not validate or compile the glob.
//! - `base` is returned verbatim; only `baseUri` is converted from URI form.
//! - Returns `None` for plain glob strings from `ExtractRelativeBase`.

/// Glob-string extraction.
#[path = "to/ExtractGlobPattern.rs"]
pub mod ExtractGlobPattern;

/// Relative-base extraction.
#[path = "to/ExtractRelativeBase.rs"]
pub mod ExtractRelativeBase;

/// Surface id constant.
#[path = "to/Surface.rs"]
pub mod Surface;

/// `baseUri.path` conversion.
#[path = "to/URIPathToNative.rs"]
pub mod URIPathToNative;

/// `file://` URI conversion.
#[path = "to/URIToPath.rs"]
pub mod URIToPath;

#[cfg(test)]
#[path = "to/Test.rs"]
mod Test;
