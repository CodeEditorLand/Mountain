//! # LibraryMountain::Environment::Core: core provider group
//!
//! ## Contract
//!
//! - Declares the `{cat}` provider modules: `MountainEnvironment`,
//!   `ProviderTraitImplMacro`, `Utility`.
//! - `MUST` keep each provider at its declared module path; the module tree is
//!   the provider registry.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its provider.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// `MountainEnvironment`: dependency injection container implementing all
/// provider traits.
pub mod MountainEnvironment;

/// The process-wide per-object ownership ledger and its family helpers.
pub mod ObjectOwnership;

/// Declarative macro that generates `Requires<dyn T>` impl blocks
/// for each provider trait on `MountainEnvironment`. Invoked as
/// `impl_provider!(Command::Executor::CommandExecutor)` from the parent file.
pub mod ProviderTraitImplMacro;

/// Shared helpers used across multiple provider implementations.
pub mod Utility;
