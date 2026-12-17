//! # Mountain::Binary::IPC::HealthCommand: SharedProcessProxy bridge
//!
//! ## What this is
//!
//! Tauri commands invoked by Wind's `SharedProcessProxy` health-check pings:
//! `ExtensionHost` (`cocoon_extension_host_health`), `Search`
//! (`cocoon_search_service_health`), `Debug` (`cocoon_debug_service_health`)
//! and `Process` (`shared_process_service_health`), each mapping the
//! renderer's service identifier onto Mountain's readiness.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own probes.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Debug;

pub mod ExtensionHost;

pub mod Search;

pub mod Process;
