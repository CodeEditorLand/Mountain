//! # LibraryMountain::IPC::ReactorDomainCommands::Decode: descriptor-driven typed decode
//!
//! ## Contract
//!
//! - `Fn::Fn(wire, arguments) -> Result<Option<Command::Enum>, String>`:
//!   returns `Ok(None)` for an unsupported wire, otherwise validates every
//!   declared argument against the descriptor and builds the typed command.
//! - A missing required argument fails with `"Missing <arg name>"`. The
//!   `environment:get` descriptor names its key `"environment key"` so the
//!   missing-key error matches the existing handler; the optional storage
//!   payload argument is named `"payload"`.
//! - A `String` argument must be a JSON string, a `Json` argument is carried
//!   verbatim (any JSON value, including `null`), a `Bool` argument must be a
//!   boolean when required and decodes to `false` when optional and absent or
//!   non-boolean, and a `Number` argument must be a JSON number.
//! - A `Path` argument delegates to `PathExtraction::Fn::Fn` and a `Content`
//!   argument delegates to `BufferBytes::Fn`, so the accepted shapes match the
//!   existing handlers for descriptors that declare them.
//! - Extra positional arguments beyond the declared ones are ignored, matching
//!   the native handlers that read only their leading slots. The six search
//!   query rows are the exception: their command carries the full positional
//!   vector verbatim because the native handlers accept an object query or a
//!   variable-length positional pattern shape.
//! - Typed string slots: `EnvironmentGet`, `ConfigurationUpdate` /
//!   `ConfigurationUpdateValue` keys, `StorageGet` / `StorageDelete` keys,
//!   `StorageSet` keys and `WorkspacesAddFolder` /
//!   `WorkspacesAddWorkSpaceFolders` / `WorkspacesRemoveFolder` /
//!   `WorkspacesRemoveWorkSpaceFolders` URIs. Polymorphic slots stay `Json` and
//!   are validated by the existing handler: configuration get/inspect keys and
//!   overrides, storage request objects, workspace folder names and the search
//!   id.
//! - Under the separate `ReactorCodecs` feature, `Decode::Fn::Fn` also runs
//!   `Decode::Validate::Fn` after a successful manual decode (whether by
//!   `Remaining::Decode` or the descriptor-driven match below): the codec for
//!   the wire is resolved from the central
//!   `ReactorCodecs::DescriptorCodec::For` table, which derives every compiled
//!   `ReactorDomainCommands` descriptor row (and, when `ReactorCommands` is
//!   also enabled, the twelve `file:*` rows) with no local fallback. That codec
//!   validates the raw arguments in decode-compatible mode
//!   (`Validate_Args_For_Decode`). Manual decode stays authoritative for
//!   acceptance, coercion and error strings; without `ReactorCodecs` the hook
//!   is not compiled and behavior is unchanged.
//!
//! ## Limits
//!
//! - Named arguments are read from the first argument object only.
//! - Decode errors for malformed arguments are this typed decoder's own strings
//!   (for example `"Missing configuration key"` matches the native update
//!   handler but `"Argument configuration key must be a string"` does not);
//!   handler outcomes for valid arguments keep the handler's error strings.
//! - Declared arguments describe the leading slots only; extra trailing
//!   arguments are not validated (and are forwarded verbatim only by the search
//!   query rows).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Argument;

pub mod DecodeArg;

pub mod DecodedValue;

pub mod Fn;

#[cfg(feature = "ReactorCodecs")]
pub mod Validate;

#[cfg(test)]
pub mod Test;
