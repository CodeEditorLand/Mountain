//! # Mountain::IPC::WindServiceHandlers::Update: update channel stubs
//!
//! ## What this is
//!
//! Update service atoms (`update:*` channel stubs): Land has no update server,
//! so all methods return idle/true/null so the workbench shows "up to date"
//! and does not retry; it declares `ApplyUpdate`, `CheckForUpdates`,
//! `DownloadUpdate`, `GetInitialState`, `IsLatestVersion` and `QuitAndInstall`.
//!
//! ## What it refuses
//!
//! - Real update behaviour: every child is a no-op stub.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ApplyUpdate;

pub mod CheckForUpdates;

pub mod DownloadUpdate;

pub mod GetInitialState;

pub mod IsLatestVersion;

pub mod QuitAndInstall;
