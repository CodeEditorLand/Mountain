//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::Starter: extension host starter channels
//!
//! Router for the `extensionHostStarter:*` handler categories; each child owns
//! one channel.

/// `extensionHostStarter:createExtensionHost` - allocate a host id.
#[path = "StarterCreate.rs"]
pub mod StarterCreate;

/// `extensionHostStarter:getExitInfo` - last observed Cocoon exit.
#[path = "StarterGetExitInfo.rs"]
pub mod StarterGetExitInfo;

/// `extensionHostStarter:kill` - restart the Cocoon extension host.
#[path = "StarterKill.rs"]
pub mod StarterKill;

/// `extensionHostStarter:start` - ensure the Cocoon host runs and report its
/// PID.
#[path = "StarterStart.rs"]
pub mod StarterStart;

/// `extensionHostStarter:waitForExit` - wait for the host to exit.
#[path = "StarterWaitForExit.rs"]
pub mod StarterWaitForExit;
