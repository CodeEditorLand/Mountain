//! # LibraryMountain::Command::Bootstrap: native command registration
//!
//! ## Contract
//!
//! - `Registration::RegisterNativeCommands::Fn(<AppHandle>, <ApplicationState>,
//!   <Relay>) -> Result<(), Error_Common::Enum>`: registers the local
//!   `mountain.helloWorld`/`mountain.openFile` handlers, the native
//!   `_workbench.pickWorkspaceFolder` picker, the route-backed descriptors from
//!   the generated command gateway (`Registry::Contribution_Gateway_Routed()`,
//!   `ContributionRegistry.rs`). The former native explorer tree-view provider
//!   registration (`workbench.view.explorer`) was removed as unreachable dead
//!   scaffolding: the workbench owns its Explorer view and no Sky/IPC route
//!   ever pulls a tree view with that id.
//! - `MUST` register the workbench-internal `_workbench.*` commands (other than
//!   the native `_workbench.pickWorkspaceFolder`) as relay routes only where
//!   `Capability/CommandRelay` is composed and `Relay` is `Some` (mechanism:
//!   `#[Rail::when]` plus `Registration::RegisterWorkbenchRelayCommands::Fn`).
//! - `MUST` skip a route whose capability this composition lacks, whose handler
//!   is unknown or whose store state is `Refused` (mechanism:
//!   `match`/`continue`).
//! - `MUST` register relay-owned routes (`CloseDocument`, `OpenWalkthrough`)
//!   only when `Relay` is `Some` (mechanism: `match` on `Relay.as_ref()`).
//! - Always returns `Ok(())`: the body has no `Err` path.
//!
//! ## Limits
//!
//! - `Validation::ValidateCommandParameters::Fn` runs at execution time in
//!   `Environment::CommandProvider::ExecuteCommand`; the registration step
//!   validates nothing beyond the handler table.
//! - Native command registration only seeds the command registry; execution and
//!   validation live in `Environment::CommandProvider`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Native command handler implementations.
pub mod Commands;

/// Command registration entry points.
pub mod Registration;

/// Argument validation for native commands.
pub mod Validation;

#[cfg(test)]
mod Test;
