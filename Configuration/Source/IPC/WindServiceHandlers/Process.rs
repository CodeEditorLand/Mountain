//! # LibraryMountain::IPC::WindServiceHandlers::Process: process and tunnel channels
//!
//! ## Contract
//!
//! - `MUST` declare the process-tunnel methods (`ProcessTunnel`), the remote
//!   tunnel channel (`RemoteTunnel`), the Playwright automation channel
//!   (`Playwright`), the utility process worker channel
//!   (`UtilityProcessWorker`) and the MCP management channels (`MCP`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// MCP management channels (`mcpManagement`, `mcpWorkbenchManagement`,
/// `mcpGalleryManifest`, `NativeMcpDiscoveryHelper`).
pub mod MCP;

/// Playwright automation channel (`playwright`).
pub mod Playwright;

/// Process tunnel methods on the `process` channel.
pub mod ProcessTunnel;

/// Remote tunnel channel (`remoteTunnel`).
pub mod RemoteTunnel;

/// Utility process worker channel (`utilityProcessWorker`).
pub mod UtilityProcessWorker;
