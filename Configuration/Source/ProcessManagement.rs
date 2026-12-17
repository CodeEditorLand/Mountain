//! # Mountain::ProcessManagement: sidecar process lifecycle
//!
//! ## What this is
//!
//! Lifecycle management for external sidecar processes: spawning with env/IPC
//! endpoints, health monitoring, automatic restarts, graceful shutdown and
//! gRPC/Vine handshakes, plus initialisation payload construction; it declares
//! `CocoonManagement` (extension host), `ExtractDevTag`, `InitializationData`
//! and `NodeResolver` and reserves ports 50051 (Mountain Vine) and 50052
//! (Cocoon Vine).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own the
//!   lifecycle.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Cocoonmanagement module.
pub mod CocoonManagement;

/// Extractdevtag module.
pub mod ExtractDevTag;

/// Initializationdata module.
pub mod InitializationData;

/// Noderesolver module.
pub mod NodeResolver;
