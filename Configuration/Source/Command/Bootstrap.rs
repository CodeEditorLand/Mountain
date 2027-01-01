//! # LibraryMountain::Command::Bootstrap: native command registration
//!
//! ## Contract
//!
//! - `Registration::RegisterNativeCommands::Fn(<AppHandle>, <ApplicationState>,
//!   <Relay>) -> Result<(), Error_Common::Enum>`: registers the local
//!   `mountain.helloWorld`/`mountain.openFile` handlers, the native
//!   `_workbench.pickWorkspaceFolder` picker and the route-backed dispatch rows
//!   from the generated command table
//!   (`Registry::Contribution_Gateway_Routed()`, `ContributionRegistry.rs`).
//!   Route registration follows the generated dispatch class; native route
//!   handler keys bind through the authored host action table and the binding
//!   gate test refuses unknown keys.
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
