//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionHost: lifecycle handlers
//!
//! ## Contract
//!
//! - `MUST` declare `DebugServiceClose`, `DebugServiceReload`,
//!   `ExtensionHostRouter`, `StarterCreate`, `StarterGetExitInfo`,
//!   `StarterKill`, `StarterStart` and `StarterWaitForExit`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the
//!   `extensionHostStarter:*` and `extensionhostdebugservice:*` channels.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// `extensionhostdebugservice:close` - notify Cocoon and emit debug-close.
pub mod DebugServiceClose;

/// `extensionhostdebugservice:reload` - notify Cocoon and emit debug-reload.
pub mod DebugServiceReload;

/// Routes extension-host starter, message and debug-service commands.
pub mod ExtensionHostRouter;

/// `extensionHostStarter:createExtensionHost` - allocate a host id.
pub mod StarterCreate;

/// `extensionHostStarter:getExitInfo` - last observed Cocoon exit.
pub mod StarterGetExitInfo;

/// `extensionHostStarter:kill` - restart the Cocoon extension host.
pub mod StarterKill;

/// `extensionHostStarter:start` - report Cocoon's PID.
pub mod StarterStart;

/// `extensionHostStarter:waitForExit` - wait for the host to exit.
pub mod StarterWaitForExit;
