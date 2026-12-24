//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::Lifecycle: lifecycle wire handlers
//!
//! ## Contract
//!
//! - `MUST` declare the lifecycle children `LifecycleAdvancePhase` and
//!   `Router`.
//! - `MUST NOT` hold a definition of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Router` owns dispatch and
//!   `LifecycleAdvancePhase` owns phase advancement.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod LifecycleAdvancePhase;

pub mod Router;
