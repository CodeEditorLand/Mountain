//! # HealthCommand - Wind SharedProcessProxy bridge
//!
//! Tauri commands invoked directly by Wind's `SharedProcessProxy`
//! health-check pings. Each is a thin probe that maps the renderer's
//! abstract service identifier onto Mountain's actual readiness state.
//!
//! Layout (one Tauri command per file, snake_case wire-bound names per
//! the Naming-Convention exception):
//! - `ExtensionHost::cocoon_extension_host_health`
//! - `Search::cocoon_search_service_health`
//! - `Debug::cocoon_debug_service_health`
//! - `Process::shared_process_service_health`
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Debug;

pub mod ExtensionHost;

pub mod Search;

pub mod Process;
