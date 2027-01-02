//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Credential: GitHub authorization context, endpoint derivation and credential resolution
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one credential
//!   type, endpoint rule or resolution step.
//! - `AuthorizationOf`, `ScopesMatch`, `NormalizeReadApiBase`,
//!   `DeriveEndpoints`, `SessionOf` and `ResolveAuthorization` resolve one
//!   authorization context through the existing authentication owner
//!   (`Common::Authentication::ContractAuthentication::GetSessions` with
//!   `silent: true`) into a normalized `GatewayClient` lease credential.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each unit.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod AuthorizationRequest;

pub mod GatewayClient;

pub mod GatewayError;

pub mod AuthorizationOf;

pub mod ScopesMatch;

pub mod NormalizeReadApiBase;

pub mod DeriveEndpoints;

pub mod SessionOf;

pub mod ResolveAuthorization;
