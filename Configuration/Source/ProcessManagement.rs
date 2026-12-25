//! # LibraryMountain::ProcessManagement: sidecar process lifecycle
//!
//! ## Contract
//!
//! - Schema index: declares `CocoonManagement`, `ExtractDevTag`,
//!   `InitializationData`, `NodeResolver` and (under `RouteServer`)
//!   `ServerManagement`; holds no definition of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own spawning, health
//!   monitoring, shutdown, handshakes, initialisation data and Node resolution.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Cocoon sidecar lifecycle: launch, health, handshake and restart.
pub mod CocoonManagement;

/// Cocoon stdout-line tag extraction for dev-log dispatch.
pub mod ExtractDevTag;

/// Console-helper spawners that suppress the console window on Windows.
pub mod HiddenCommand;

/// Bootstrap payload construction for Sky and Cocoon.
pub mod InitializationData;

/// Node.js binary resolution for spawning Cocoon.
pub mod NodeResolver;

/// Vanilla Node server lifecycle for the `Workbench=Server` route.
#[cfg(feature = "RouteServer")]
pub mod ServerManagement;
