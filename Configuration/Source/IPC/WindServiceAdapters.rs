//! # LibraryMountain::IPC::WindServiceAdapters: Mountain -> Wind service bridge
//!
//! ## Contract
//!
//! - `MUST` expose Mountain's sandbox configuration and runtime providers in
//!   Wind's service shapes; each child owns one adapter or data DTO.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each adapter.
//! - `FileToDiff`, `FileToOpenOrCreate`, `FilesToWait`, `Logger`, `OSInfo` and
//!   `Profiles` live under the `Types` category;
//!   `MountainSandboxConfiguration`, `WindConfigurationService`,
//!   `WindDesktopConfiguration`, `WindEnvironmentService`, `WindFileService`,
//!   `WindServiceAdapter` and `WindStorageService` are the remaining children.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod MountainSandboxConfiguration;

pub mod WindConfigurationService;

pub mod WindDesktopConfiguration;

pub mod WindEnvironmentService;

pub mod WindFileService;

pub mod WindServiceAdapter;

pub mod WindStorageService;

pub mod Types;
