//! # Mountain::RPC::Configuration: configuration RPC service
//!
//! ## What this is
//!
//! Configuration RPC service: `ConfigurationService::Struct` owns the
//! key/value store, while `ConfigurationScope::Enum` and
//! `ConfigurationUpdate::Struct` are the wire DTOs.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   settings.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ConfigurationScope;

/// Configuration service: reads and writes key/value settings on behalf of the
/// extension host.
pub mod ConfigurationService;

/// Configuration update DTO: carries a key, value, and scope for a single
/// configuration change.
pub mod ConfigurationUpdate;
