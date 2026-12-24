//! # LibraryMountain::Vine::Server::RendererService::Protocol: request/response helpers
//!
//! ## Contract
//!
//! - Declares the protocol helpers: `ErrorResponse`, `FilterMatches`,
//!   `ParseParameters`, `SuccessResponse`, `ValidateMethod` and
//!   `ValidateParameter`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

/// Builds a JSON-RPC error response.
pub mod ErrorResponse;

/// Matches a watch filter against a channel.
pub mod FilterMatches;

/// Parses a request parameter payload.
pub mod ParseParameters;

/// Builds a JSON-RPC success response.
pub mod SuccessResponse;

/// Validates a method name.
pub mod ValidateMethod;

/// Validates a parameter payload.
pub mod ValidateParameter;
