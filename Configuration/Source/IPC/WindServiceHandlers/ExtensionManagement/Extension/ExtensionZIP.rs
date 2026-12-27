//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionZIP: extension zip and VSIX packaging
//!
//! ## Contract
//!
//! - `Fn::Fn(Extension) -> Result<Value, String>`: zips the directory at
//!   `Extension["location"]` into `~/.fiddee/cache/extensions/<name>.zip` and
//!   answers its `file://` URI component.
//! - `Directory_To_VSIX::Fn(Source) -> Result<Value, String>`: packages an
//!   unpacked extension directory under `extension/` into
//!   `~/.fiddee/cache/extensions/<name>.vsix` and answers its `file://` URI.
//! - `MUST` fail rather than return a truncated archive on a read or write
//!   error (mechanism: `Result`).
//! - Refuses a missing or non-directory location and a missing `package.json`
//!   in `Directory_To_VSIX::Fn` with error strings (mechanism: `Result`,
//!   `match`).
//!
//! ## Limits
//!
//! - Does not delete or invalidate an existing archive with the same name.
//! - Omits empty directories and file metadata beyond names and bytes.
//!
//! Implementation detail: `Add_Directory::Fn` is shared by `Fn::Fn` and
//! `Directory_To_VSIX::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Add_Directory;

pub mod Fn;

pub mod Directory_To_VSIX;
