//! # LibraryMountain::RPC::CocoonService::Debug: debug-session handlers
//!
//! ## Contract
//!
//! - Declares `RegisterDebugAdapter`, `StartDebugging` and `StopDebugging`, the
//!   three debug-domain `CocoonService` handler modules.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own debug sessions.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Registers a Cocoon debug adapter and announces it on `sky://debug/register`.
pub mod RegisterDebugAdapter;

/// Starts a debug session and emits `sky://debug/start`.
pub mod StartDebugging;

/// Ends a debug session and emits `sky://debug/sessionEnd`.
pub mod StopDebugging;
