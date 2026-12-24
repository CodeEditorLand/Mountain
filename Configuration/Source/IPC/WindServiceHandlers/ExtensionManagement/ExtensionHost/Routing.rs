//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::Routing: extension host routing and shared helpers
//!
//! Router for the extension-host router and shared sidecar resolution; each
//! child owns one module.

/// Routes extension-host starter, message and debug-service commands.
#[path = "ExtensionHostRouter.rs"]
pub mod ExtensionHostRouter;

/// Shared debug-service sidecar resolution.
#[path = "Shared.rs"]
pub mod Shared;
