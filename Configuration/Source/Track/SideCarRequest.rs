//! # Mountain::Track::SideCarRequest: sidecar request dispatch
//!
//! ## What this is
//!
//! Sidecar request dispatch; callers spell
//! `Track::SideCarRequest::DispatchSideCarRequest::DispatchSideCarRequest`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the child owns dispatch.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Sidecar RPC request dispatcher.
pub mod DispatchSideCarRequest;
