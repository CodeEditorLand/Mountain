//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Paths: managed-settings file location and size cap
//!
//! ## Contract
//!
//! - `ManagedFile() -> PathBuf`: returns the platform's well-known
//!   `managed-settings.json` path from the generated `Constants` module
//!   (`ManagedSettingsMacOS`, `ManagedSettingsLinux`,
//!   `ManagedSettingsWindowsVendor` + `ManagedSettingsFileName` under
//!   `%ProgramFiles%`, with
//!   `Common::Probe::Root::Root::WindowsProgramFiles::Const` as the fallback).
//! - `MaxSize: u64`: upper bound (1 MiB) on the size of the file read into the
//!   process.
//!
//! ## Limits
//!
//! - Does not read or check the file; `FileGetRaw` enforces `MaxSize` and
//!   treats an oversized file as absent.
//! - Platforms other than macOS, Linux and Windows fall back to the Linux path.
//!
//! Because: the managed-settings locations are upstream knowledge reflected
//! into `Generated/Rest/Constants.rs`; this consumer holds no path literal.

pub mod MaxSize;

pub mod ManagedFile;
