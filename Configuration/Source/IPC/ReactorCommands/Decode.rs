//! # LibraryMountain::IPC::ReactorCommands::Decode: descriptor-driven typed decode
//!
//! ## Contract
//!
//! - `Fn::Fn(wire, arguments) -> Result<Option<Command::Enum>, String>`:
//!   returns `Ok(None)` for an unsupported wire, otherwise validates every
//!   declared argument against the descriptor and builds the typed command.
//! - A missing required argument fails with `"Missing <arg name>"`; the
//!   descriptors name the readFile/stat/exists/writeFile/delete path `"file
//!   path"`, the readdir/mkdir path `"directory path"`, the realpath path
//!   `"path"`, the writeFile content `"file content"`, the delete optional flag
//!   `"recursive"`, and the rename/move/copy/cloneFile paths `"source path"`
//!   and `"target path"` so the errors match the existing handlers.
//! - A `Path` argument delegates to `PathExtraction::Fn::Fn`, accepting a plain
//!   string, `fsPath`, `path` or `file://` `external`.
//! - A `Content` argument delegates to `BufferBytes::Fn`, so the accepted write
//!   payload shapes and their error strings match `FileWriteNative`.
//! - Under the separate `ReactorCodecs` feature, `Decode::Fn::Fn` also runs
//!   `Decode::Validate::Fn` after a successful manual decode: the derived
//!   `ReactorCodecs::DescriptorCodec::For(wire)` validates the raw arguments in
//!   decode-compatible mode (`Validate_Args_For_Decode`). Decode remains
//!   authoritative for acceptance, coercion and error strings; without
//!   `ReactorCodecs` the hook is not compiled and behavior is unchanged.
//!
//! ## Limits
//!
//! - Named arguments are read from the first argument object only.
//! - Codec validation is a post-decode structural consistency gate; it adds no
//!   new rejections for the twelve descriptor-backed wires.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Argument;

pub mod DecodeArg;

pub mod DecodedValue;

pub mod Fn;

#[cfg(feature = "ReactorCodecs")]
pub mod Validate;
