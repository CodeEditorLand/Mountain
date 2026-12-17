//! # Mountain::IPC::WindServiceAdapters: Mountain → Wind bridge
//!
//! ## What this is
//!
//! Takes Mountain's sandbox config and runtime providers and exposes them in
//! Wind's expected shape (`WindDesktopConfiguration`, `WindFileService`,
//! `WindStorageService`, `WindConfigurationService`, `WindEnvironmentService`);
//! the `WindServiceAdapter` factory holds the runtime handle and produces
//! per-domain wrappers on demand. Siblings: `FileToDiff`,
//! `FileToOpenOrCreate`, `FilesToWait`, `Logger`,
//! `MountainSandboxConfiguration`, `OSInfo` and `Profiles`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   adapter.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod FileToDiff;

pub mod FileToOpenOrCreate;

pub mod FilesToWait;

pub mod Logger;

pub mod MountainSandboxConfiguration;

pub mod OSInfo;

pub mod Profiles;

pub mod WindConfigurationService;

pub mod WindDesktopConfiguration;

pub mod WindEnvironmentService;

pub mod WindFileService;

pub mod WindServiceAdapter;

pub mod WindStorageService;
