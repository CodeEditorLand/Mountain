//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::DebugService: extension host debug-service channels
//!
//! Router for the `extensionhostdebugservice:*` handler categories; each child
//! owns one channel.

/// `extensionhostdebugservice:close` - notify Cocoon and emit debug-close.
#[path = "DebugServiceClose.rs"]
pub mod DebugServiceClose;

/// `extensionhostdebugservice:reload` - notify Cocoon and emit debug-reload.
#[path = "DebugServiceReload.rs"]
pub mod DebugServiceReload;
