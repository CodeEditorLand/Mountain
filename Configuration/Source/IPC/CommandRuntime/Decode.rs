//! # LibraryMountain::IPC::CommandRuntime::Decode: descriptor-driven typed decode
//!
//! ## Contract
//!
//! - `Fn::Fn::<S>(wire, arguments) -> Result<Option<S::Command>, String>`:
//!   returns `Ok(None)` for a wire outside slice `S`'s descriptor table,
//!   otherwise validates every declared argument against the descriptor and
//!   builds the typed command of slice `S` (`Command::File::Enum` or
//!   `Command::Domain::Enum`). `S::Decode` delegates to the private slice
//!   decode functions `Fn::File` / `Fn::Domain`.
//! - A missing required argument fails with `"Missing <arg name>"`; the
//!   descriptors own the human-facing names (for example `"file path"`,
//!   `"directory path"`, `"source path"`, `"target path"`, `"file content"`,
//!   `"recursive"`, `"environment key"` and `"configuration value"`).
//! - A `Path` argument delegates to `PathExtraction::Fn::Fn` (plain string,
//!   `fsPath`, `path` or `file://` `external`); a `Content` argument delegates
//!   to `BufferBytes::Fn`; `String` requires a JSON string; `JSON` accepts any
//!   JSON value verbatim; a `Bool` requires a boolean when required and decodes
//!   to `false` when optional and absent or non-boolean; `Number` requires a
//!   JSON number.
//! - Under `ReactorCodecs`, `Validate::Fn` runs after a successful manual
//!   decode and validates the raw arguments through the central
//!   `ReactorCodecs::DescriptorCodec::For(wire)` table in decode-compatible
//!   mode (`Validate_Args_For_Decode`). Manual decode stays authoritative for
//!   acceptance, coercion and error strings; a codec failure is returned as the
//!   structured `CodecError` rendered with `Display`.
//! - The domain slice's remaining decode rules (56 rows whose handlers own
//!   their coercers and error strings) live in `Remaining` and run first in
//!   `Fn::Domain`, before the descriptor-driven match and generic validation.
//!
//! ## Limits
//!
//! - Named arguments are read from the first argument object only; extra
//!   trailing positional arguments are ignored (the search, `localPty`, `git`
//!   and workspace rows forward the full positional vector verbatim through
//!   `Command::Domain::Enum`).
//! - Codec validation is a post-decode structural consistency gate; it adds no
//!   new rejections for descriptor-backed wires.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Argument;

pub mod DecodeArg;

pub mod DecodedValue;

pub mod Fn;

#[cfg(feature = "ReactorDomainCommands")]
pub mod Remaining;

#[cfg(feature = "ReactorCodecs")]
pub mod Validate;

#[cfg(all(test, feature = "ReactorDomainCommands"))]
pub mod Test;
