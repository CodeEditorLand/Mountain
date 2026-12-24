//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Response: response builders and validation
//!
//! ## Contract
//!
//! - Declares the response children: `CreateErrorResponse`,
//!   `CreateSuccessResponse` and `ValidateRequest`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one builder or
//!   validator.

/// Builds a JSON-RPC error response.
pub mod CreateErrorResponse;

/// Builds a JSON-RPC success response.
pub mod CreateSuccessResponse;

/// Validates a generic request.
pub mod ValidateRequest;
