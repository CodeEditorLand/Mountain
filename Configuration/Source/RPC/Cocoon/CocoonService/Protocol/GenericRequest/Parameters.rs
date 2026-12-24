//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters: shape adapters
//!
//! ## Contract
//!
//! - Declares four category routers over the shape adapters: `Field` (`At`,
//!   `Text`, `Flag`), `Resource` (`Uri`, `Uri_At`, `Uri_Field`), `Location`
//!   (`Path`) and `Buffer` (`Bytes`).
//! - `Field::At::Fn(&Value, &str, usize) -> Option<&Value>`: reads an object
//!   field or a positional array element.
//! - `Field::Text::Fn(&Value, &str, usize) -> String`: string at an object
//!   field or positional index (unwrapping `{ "value": ... }`); `""` when
//!   absent.
//! - `Field::Flag::Fn(&Value, &str, usize) -> bool`: boolean at an object field
//!   or positional index; `false` when absent.
//! - `Resource::Uri::Fn(&Value) -> String`, `Resource::Uri_At::Fn(&Value,
//!   usize) -> String` and `Resource::Uri_Field::Fn(&Value, &str, usize) ->
//!   String`: URI text from a bare string, `{ "uri": ... }`, a VS Code
//!   `UriComponents` object (`scheme` + `path`), or a positional value.
//! - `Location::Path::Fn(&Value) -> String`: filesystem path text from a bare
//!   string, `{ "path": ... }`, or a positional URI.
//! - `Buffer::Bytes::Fn(&Value, &str, usize) -> Vec<u8>`: bytes from an object
//!   field or positional index, accepting a number array, a base64 string, a
//!   `{ "buffer": ... }` VSBuffer wrapper and a numeric-keyed object produced
//!   by `JSON.stringify(Uint8Array)`.
//! - Re-exports each category so `Parameters::<Name>` keeps naming every
//!   adapter module directly.
//! - `MUST` accept both the object shape and the positional-array shape; the
//!   object shape keeps its original meaning.
//!
//! ## Limits
//!
//! - Does not validate URIs or paths; a non-`file` scheme is rendered as
//!   `scheme:path` (or `scheme://authority/path`).
//! - A base64 decoding failure becomes an empty byte vector.
//! - Only the first positional value is used for single-URI parameters.
//!
//! Because: Cocoon's Relay sends the MainThread positional argument array,
//! while the legacy GenericRequest callers send named object fields.

/// Object-field or positional-array scalar readers.
pub mod Field;

/// URI text readers.
pub mod Resource;

/// Filesystem path reader.
pub mod Location;

/// Byte-vector reader.
pub mod Buffer;

pub use Field::*;

pub use Resource::*;

pub use Location::*;

pub use Buffer::*;
