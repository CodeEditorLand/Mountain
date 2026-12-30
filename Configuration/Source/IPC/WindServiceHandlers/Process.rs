//! # LibraryMountain::IPC::WindServiceHandlers::Process: process channels
//!
//! ## Contract
//!
//! - `MUST` declare the Playwright automation channel (`Playwright`), the
//!   utility process worker channel (`UtilityProcessWorker`) and the MCP
//!   management channels (`MCP`). Remote and process tunnels are not exposed
//!   as IPC channels: Land ships no tunnel service, tunnel CLI or GitHub
//!   credentials, and the stock workbench owns extension tunnel providers
//!   through `MainThreadTunnelService` over the Cocoon-backed ext-host RPC.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// MCP management channels (`mcpManagement`, `mcpWorkbenchManagement`,
/// `mcpGalleryManifest`, `NativeMCPDiscoveryHelper`).
pub mod MCP;

/// Playwright automation channel (`playwright`).
pub mod Playwright;

/// Utility process worker channel (`utilityProcessWorker`).
pub mod UtilityProcessWorker;
