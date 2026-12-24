//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost: lifecycle handlers
//!
//! ## Contract
//!
//! - `MUST` keep `DebugServiceClose` and `DebugServiceReload` under the
//!   `DebugService` category, `StarterCreate`, `StarterGetExitInfo`,
//!   `StarterKill`, `StarterStart` and `StarterWaitForExit` under the `Starter`
//!   category, and `ExtensionHostRouter` and `Shared` under the `Routing`
//!   category.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the
//!   `extensionHostStarter:*` and `extensionhostdebugservice:*` channels.
//!
//! ## Categories
//!
//! - `DebugService` groups the debug-service channels: `DebugServiceClose` and
//!   `DebugServiceReload`.
//! - `Starter` groups the extension-host starter channels: `StarterCreate`,
//!   `StarterGetExitInfo`, `StarterKill`, `StarterStart` and
//!   `StarterWaitForExit`.
//! - `Routing` groups the extension-host router and shared sidecar resolution:
//!   `ExtensionHostRouter` and `Shared`.
//!
//! All categories are public and re-exported at this root, so every original
//! path (`ExtensionHost::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod DebugService;

pub mod Starter;

pub mod Routing;

pub use DebugService::*;

pub use Starter::*;

pub use Routing::*;
