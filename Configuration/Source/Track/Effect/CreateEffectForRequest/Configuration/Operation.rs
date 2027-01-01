//! # CreateEffectForRequest::Configuration::Operation: configuration inspection and update operations
//!
//! ## Contract
//!
//! - `UpdateConfigurationValueAndNotify::Fn(&ApplicationRunTime,
//!   ConfigurationRequest::RequestConfigurationRequest, &str) -> Result<Value,
//!   String>`: updates a configuration value through the provider; the provider
//!   itself emits `sky://configuration/changed` and sends Cocoon the full
//!   configuration snapshot plus change once per successful write.
//! - `InspectValue::Fn(&ApplicationRunTime, String, Overrides::DTOOverrides) ->
//!   Result<Value, String>`: inspects one configuration key for the requested
//!   overrides.
//!
//! ## Limits
//!
//! - Does not duplicate provider notifications or roll back failed writes.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Configuration update operation.
#[path = "Operation/UpdateConfigurationValueAndNotify.rs"]
pub mod UpdateConfigurationValueAndNotify;

/// Configuration inspect operation.
#[path = "Operation/InspectValue.rs"]
pub mod InspectValue;
