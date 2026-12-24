//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction: path decode
//!
//! ## Contract
//!
//! - `Fn::Fn(Argument: &Value) -> Result<String, String>`: extracts a path from
//!   a plain string, else a non-empty `fsPath`, else a non-empty `path`, else a
//!   `file://` `external`; `fsPath` is returned as sent, the other forms go
//!   through `NormalizeURIPath::Fn`.
//! - `PercentDecode::Fn(Input: &str) -> String`: delegates to
//!   `crate::VSCode::base::common::uri::URI::percentDecode::Fn`.
//! - `MUST` remap `/User/` (and `/User`) onto `UserdataDir::Get::Fn` and
//!   `/Static/Application/` (or the slash-less form) onto
//!   `ApplicationRoot::Get::Fn` (mechanism: `ResolveUserdataPath::Fn` /
//!   `ResolveStaticApplicationPath::Fn`).
//! - `MUST` strip the leading `/` from `/C:/...` and replace `/` with `\` on
//!   Windows (mechanism: `#[cfg(target_os = "windows")]` branch).
//! - Refuses a non-string/non-URI argument with `"File path must be a string or
//!   URI object with path/fsPath field"` (mechanism: `match` + `Err(String)`).
//!
//! ## Limits
//!
//! - An `external` value without the `file://` scheme is not accepted.
//! - `fsPath` is not percent-decoded, remapped or Windows-normalised; it is
//!   returned verbatim when non-empty.
//! - An empty `fsPath` or `path` is skipped and the next shape is tried.
//!
//! Test harness: `Test` proves path extraction prefers `fsPath` over `path`,
//! percent-decodes `path`, strips `file://` from `external`, and refuses
//! non-string or empty arguments.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Fn;

pub mod NormalizeURIPath;

pub mod ResolveUserdataPath;

pub mod ResolveStaticApplicationPath;

pub mod PercentDecode;

#[cfg(test)]
mod Test;
