//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Response::ErrorResponse: upstream error tuple for one `GatewayError`

/// Formats the upstream error response tuple for one `GatewayError`.
pub(in crate::IPC::WindServiceHandlers::GitHub) fn Fn(Error: &GatewayError) -> Value {
	RequestErrorResponse::Fn(&Error.Message, Error.Kind)
}

use serde_json::Value;

use super::super::Credential::GatewayError::Struct as GatewayError;
use super::RequestErrorResponse;
