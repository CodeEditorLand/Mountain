//! # LibraryMountain::RPC::Configuration: configuration RPC service
//!
//! ## Contract
//!
//! - Declares the configuration children: `ConfigurationScope` (the scope
//!   enum), `ConfigurationService` (the key/value store) and
//!   `ConfigurationUpdate` (the update DTO).
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one configuration
//!   concern.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Configuration scope: where a setting applies (`Global`, `Workspace` or
/// `Folder`).
pub mod ConfigurationScope;

/// Configuration service: in-memory key/value setting store.
pub mod ConfigurationService;

/// Configuration update DTO: carries a key, value, and scope for a single
/// configuration change.
pub mod ConfigurationUpdate;
