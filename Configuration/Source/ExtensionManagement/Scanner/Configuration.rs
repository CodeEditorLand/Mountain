//! # LibraryMountain::ExtensionManagement::Scanner::Configuration: default configurations
//!
//! ## Contract
//!
//! - `CollectDefaultConfigurations::Fn`: merges every scanned extension's
//!   `contributes.configuration.properties` defaults into one map.
//! - `ProcessConfigurationProperties::Fn`: recursive dotted-path flattening of
//!   nested configuration properties.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// Collects default configuration values from scanned extensions.
pub mod CollectDefaultConfigurations;

/// Recursively flattens nested configuration properties.
pub mod ProcessConfigurationProperties;
