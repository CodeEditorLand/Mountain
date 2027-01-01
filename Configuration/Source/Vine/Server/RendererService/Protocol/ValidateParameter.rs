//! # LibraryMountain::Vine::Server::RendererService::Protocol::ValidateParameter: payload validation
//!
//! ## Contract
//!
//! - `Fn(Parameter) -> Result<(), String>`: validates a parameter payload: at
//!   most `ServiceConfig::MaxParameterBytes::Const`.
//!
//! ## Limits
//!
//! - Length is measured in bytes.

/// Validates a parameter payload: at most `ServiceConfig::MaxParameterBytes`.
pub(in super::super) fn Fn(Parameter: &[u8]) -> Result<(), String> {
	if Parameter.len() > ServiceConfig::MaxParameterBytes::Const {
		return Err("Request parameter size exceeds limit".to_string());
	}

	Ok(())
}

use super::super::Contract::ServiceConfig;
