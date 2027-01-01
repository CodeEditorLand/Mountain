//! # LibraryMountain::RPC::Service::Configuration::ConfigurationUpdate: configuration update DTO
//!
//! ## Contract
//!
//! - `Struct { key, value, scope }`: serializable configuration change carrying
//!   the setting key, its new JSON value and the scope it applies to.
//! - `MUST` serialize field names verbatim as `key`, `value` and `scope`
//!   (mechanism: derived `Serialize`/`Deserialize`).
//!
//! ## Limits
//!
//! - Does not validate that `value` matches the setting's expected type.
//! - Holds no behaviour: it is a plain data struct.

/// Configuration update: carries a key, value, and scope for a single
/// configuration change.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigurationConfigurationUpdateRowType {
	/// Configuration setting key.
	pub key: String,

	/// New value for the setting.
	pub value: serde_json::Value,

	/// Scope the change applies to.
	pub scope: ConfigurationScope::ConfigurationConfigurationScopeEnumType,
}

use serde::{Deserialize, Serialize};

use crate::RPC::Configuration::ConfigurationScope;
