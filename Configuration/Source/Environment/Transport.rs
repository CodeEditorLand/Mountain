//! # LibraryMountain::Environment::Transport: transport provider group
//!
//! ## Contract
//!
//! - Declares the `{cat}` provider modules: `IPCProvider`, `StorageProvider`,
//!   `SourceControlManagementProvider`.
//! - `MUST` keep each provider at its declared module path; the module tree is
//!   the provider registry.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its provider.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// `IPCProvider`: implements `IPC::Provider::Trait`.
pub mod IPCProvider;

/// `StorageProvider`: implements `Storage::Provider::Trait`.
pub mod StorageProvider;

/// `SourceControlManagementProvider`: exposes SCM repository state and actions.
pub mod SourceControlManagementProvider;
