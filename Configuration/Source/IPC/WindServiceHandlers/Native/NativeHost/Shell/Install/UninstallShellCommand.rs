//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Install::UninstallShellCommand: removes the CLI link
//!
//! ## Contract
//!
//! - `Fn::Fn(_Arguments) -> Result<Value, String>`: removes
//!   `/usr/local/bin/land` and returns `true`, including when the symlink is
//!   already absent; on macOS a `PermissionDenied` error retries with
//!   `osascript` and administrator privileges, passing the path through
//!   `SH_TARGET`. On Windows it removes `land.cmd` from the per-user shim
//!   directory and drops that directory from the user `Path`.
//! - `MUST` pass the target to `osascript` through the environment and quote it
//!   with `quoted form of` (mechanism: `.env("SH_TARGET", ...)` and the
//!   AppleScript expression).
//! - Refuses a permission error that cannot be elevated and any other removal
//!   failure when `Err` carries a formatted message (mechanism: `Result` and
//!   `match` arms).
//!
//! ## Limits
//!
//! - Does not verify that the target is a symlink before removing it.
//! - `_Arguments` is ignored; the CLI name and directory are fixed constants.
//!
//! Implementation detail: `CLIName::Const` and `SymlinkDirectory::Const` are
//! read only by `Fn::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CLIName;

pub mod SymlinkDirectory;

pub mod Fn;
