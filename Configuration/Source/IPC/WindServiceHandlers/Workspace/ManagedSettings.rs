//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings: managed-settings channels
//!
//! ## Contract
//!
//! - `MUST` declare the children `FileGetManaged`, `FileGetRaw`,
//!   `NativeGetManaged`, `NativeUpdatePolicyDefinitions`, `Normalize`, `Paths`,
//!   `Router` and `State`.
//! - `MUST NOT` hold a definition of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Router` owns dispatch and the
//!   `File*` / `Native*` children own the handlers.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod FileGetManaged;

pub mod FileGetRaw;

pub mod NativeGetManaged;

pub mod NativeUpdatePolicyDefinitions;

pub mod Normalize;

pub mod Paths;

pub mod Router;

pub mod State;
