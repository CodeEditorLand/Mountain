//! # GenericRequest::FileSystem::Provider::ProviderForward: bridge helpers for non-`file` schemes
//!
//! ## Contract
//!
//! - `Text::Fn(<Params>, <PreferURI>) -> String`: reads the request's URI or
//!   path text from the generic parameters, falling back to the other extractor
//!   when the preferred one is empty.
//! - `Resource::Fn(<Params>, <Raw>) -> Value`: URI components for the first URI
//!   argument, preferring a raw URI object in `Params` over parsing `Raw`.
//! - `Flag::Fn(<Params>, <Key>, <Default>) -> bool`: reads a boolean from the
//!   object field `Key` or from `options`/`opts`'s `Key`, falling back to
//!   `Default`.
//! - `ForwardError::Fn(<RequestID>, <Operation>, <Message>) ->
//!   Response<GenericResponse>`: `FileSystem::Err::Fn` with code `-32000` and
//!   `"<Operation>: <Message>"`.
//! - `StatJSON::Fn(<Reply>) -> Result<Value, String>`: converts an ext-host
//!   `IStat` reply to `{is_directory, is_file, mtime, size, type}`.
//! - `DirectoryRecords::Fn(<Entries>) -> Vec<Value>`: sorts by name and maps
//!   `(Name, FileTypeBits)` to `{name, type}` where `type` is `2` for a
//!   directory and `1` otherwise.
//! - Refuses a non-object stat reply and a non-array/non-pair directory reply
//!   with `Err(String)` (mechanism: `Bridge` conversion functions).
//!
//! ## Limits
//!
//! - The helpers only shape replies; the caller owns the operation label used
//!   in `ForwardError` and the choice of read versus write timeout.
//! - `DirectoryRecords` collapses a symlink-to-directory bitmask to `1` or `2`;
//!   the detailed bitmask is only available through
//!   `Bridge::ReadDirectory::Fn`.

/// Reads the URI/path text, preferring the requested extractor.
pub mod Text;

/// Builds URI components for the first URI argument.
pub mod Resource;

/// Reads a boolean flag from the top-level object or `options`/`opts`.
pub mod Flag;

/// Builds a `-32000` error response labelled with the operation.
pub mod ForwardError;

/// Converts a `fs.stat` reply into the generic stat shape.
pub mod StatJSON;

/// Maps directory entries to sorted `{name, type}` records.
pub mod DirectoryRecords;
