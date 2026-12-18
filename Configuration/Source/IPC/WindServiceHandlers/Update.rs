//! # Mountain::IPC::WindServiceHandlers::Update: update channel
//!
//! ## What this is
//!
//! Update service atoms (`update:*` channel): `CheckForUpdates` and
//! `IsLatestVersion` read the newest release from the product's release feed
//! and compare it with the running version; `GetInitialState`, `DownloadUpdate`,
//! `ApplyUpdate` and `QuitAndInstall` keep the idle shape because installation
//! is the platform installer's job; it declares `ApplyUpdate`,
//! `CheckForUpdates`, `DownloadUpdate`, `GetInitialState`, `IsLatestVersion`,
//! `QuitAndInstall` and private `Shared`.
//!
//! ## What it refuses
//!
//! - A feed that cannot be read: reported in the state's `error` field (and
//!   `isLatestVersion` answers false), never reported as up to date.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ApplyUpdate;

pub mod CheckForUpdates;

pub mod DownloadUpdate;

pub mod GetInitialState;

pub mod IsLatestVersion;

pub mod QuitAndInstall;

pub(crate) mod Shared;
