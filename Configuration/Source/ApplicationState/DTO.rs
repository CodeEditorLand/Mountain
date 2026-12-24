//! # LibraryMountain::ApplicationState::DTO: state DTOs
//!
//! ## Contract
//!
//! - `MUST` declare one module per DTO, each matching the Cocoon wire format in
//!   camelCase JSON.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the category routers own each DTO
//!   family.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Document and RPC edit DTOs.
pub mod Document;

/// Extension description and provider registration DTOs.
pub mod Extension;

/// Diagnostic marker DTOs.
pub mod Marker;

/// Output channel, terminal, tree view, webview and window DTOs.
pub mod Surface;

/// Merged configuration and workspace folder DTOs.
pub mod Workspace;
