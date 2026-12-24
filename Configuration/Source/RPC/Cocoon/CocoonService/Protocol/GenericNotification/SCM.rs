//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SCM: source-control notifications
//!
//! ## Contract
//!
//! - Declares `RegisterSCMProvider`, `RegisterSCMResourceGroup`,
//!   `UpdateSCMGroup` and `UnregisterSCMProvider`, the legacy notification
//!   handlers for the SCM provider, group and unregistration methods.
//! - `MUST` keep these methods out of the generic provider branch so
//!   `register_scm_provider` and `register_scm_resource_group` are never
//!   swallowed by `LanguageProviders::Dispatch::Fn`.
//!
//! ## Limits
//!
//! - Mirrors the active Vine notification handlers through
//!   `MountainEnvironment` rather than constructing a `VineHost`; it does not
//!   call Vine directly.
//!
//! Implementation detail: the shared parsing and URI helpers are used by
//! several children, so they live in their own child modules beside the
//! handlers.

/// Handles `register_scm_provider`.
pub mod RegisterSCMProvider;

/// Handles `register_scm_resource_group`.
pub mod RegisterSCMResourceGroup;

/// Handles `update_scm_group`.
pub mod UpdateSCMGroup;

/// Handles `unregister_scm_provider`.
pub mod UnregisterSCMProvider;

/// Shared SCM parsing and URI helpers.
mod Helper;
