//! # Mountain::RPC::CocoonService::Debug: debug handlers
//!
//! ## What this is
//!
//! Debug-domain handlers for `CocoonService`: `RegisterDebugAdapter::Fn`,
//! `StartDebugging::Fn` and `StopDebugging::Fn`; it declares all three
//! children and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own debug
//!   sessions.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// RegisterDebugAdapter handler: registers a debug adapter with the
/// environment.
pub mod RegisterDebugAdapter;

/// StartDebugging handler: starts a debugging session.
pub mod StartDebugging;

/// StopDebugging handler: stops an active debugging session.
pub mod StopDebugging;
