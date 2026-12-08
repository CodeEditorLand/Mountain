//! # Wind service adapters
//!
//! Mountain → Wind bridge: takes Mountain's sandbox config
//! and runtime providers, exposes them in Wind's expected
//! shape (`WindDesktopConfiguration::Struct`,
//! `WindFileService::Struct`, `WindStorageService::Struct`,
//! `WindConfigurationService::Struct`,
//! `WindEnvironmentService::Struct`). The
//! `WindServiceAdapter::Struct` factory holds the runtime
//! handle and produces the per-domain wrappers on demand.
//!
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
