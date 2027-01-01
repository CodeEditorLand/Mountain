//! # LibraryMountain::Command::Bootstrap::Registration: command registration entry points
//!
//! ## Contract
//!
//! - `RegisterNativeCommands::Fn`: registers the local `mountain.helloWorld`/
//!   `mountain.openFile` handlers, the native `_workbench.pickWorkspaceFolder`
//!   picker and the route-backed dispatch rows from the generated command table
//!   (`Command::Registry::Contribution_Gateway_Routed()`).
//! - `RegisterWorkbenchRelayCommands::Fn`: registers the workbench-internal
//!   `_workbench.*` commands as relay routes, compiled only where
//!   `Capability/CommandRelay` is composed.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own registration.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Registers the native commands, generated routes and explorer tree-view
/// provider with the application state.
pub mod RegisterNativeCommands;

/// Registers the workbench-internal commands that Sky's own command service
/// owns as relay routes.
pub mod RegisterWorkbenchRelayCommands;
