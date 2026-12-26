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
//!
//! ## Limits
//!
//! - Named arguments are read from the first argument object only.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Argument;

pub mod DecodeArg;

pub mod DecodedValue;

pub mod Fn;
