//! # Mountain::IPC::WindServiceHandlers::Lifecycle: lifecycle handlers
//!
//! ## What this is
//!
//! Lifecycle command handlers for phase management and graceful shutdown; it
//! declares `LifecycleAdvancePhase` and `Router` and holds no definition of its
//! own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Router` owns dispatch.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod LifecycleAdvancePhase;

pub mod Router;
