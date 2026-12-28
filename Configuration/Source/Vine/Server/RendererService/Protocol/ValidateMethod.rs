//! # LibraryMountain::Vine::Server::RendererService::Protocol::ValidateMethod: method name validation
//!
//! ## Contract
//!
//! - `Fn(Method) -> Result<(), String>`: validates a method name: non-empty and
//!   at most `ServiceConfig::MaxMethodNameLength::Const` bytes.
//!
//! ## Limits
//!
//! - Length is measured in bytes.

/// Validates a method name: non-empty and at most
/// `ServiceConfig::MaxMethodNameLength` bytes.
pub(in super::super) fn Fn(Method:&str) -> Result<(), String> {

	if Method.is_empty() {
		return Err("Method name cannot be empty".to_string());
	}

	if Method.len() > ServiceConfig::MaxMethodNameLength::Const {
		return Err(format!(
			"Method name exceeds maximum length of {} characters",

			ServiceConfig::MaxMethodNameLength::Const
		));
	}

	Ok(())
}

use super::super::Contract::ServiceConfig;
