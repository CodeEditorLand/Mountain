//! # LibraryMountain::Binary::IPC::Process::HealthCommand: SharedProcessProxy health probes
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
//!
//! ## Contract
//!
//! - Declares the health-probe modules invoked by Wind's `SharedProcessProxy`;
//!   each maps a renderer service identifier onto Mountain readiness.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each probe.

/// Debug-adapter health probe for `cocoon_debug_service_health`.
pub mod Debug;

/// Extension-host health probe for `cocoon_extension_host_health`.
pub mod ExtensionHost;

/// Search-service health probe for `cocoon_search_service_health`.
pub mod Search;

/// Shared-process health probe for `shared_process_service_health`.
pub mod Process;
