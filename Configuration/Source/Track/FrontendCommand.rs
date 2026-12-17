//! # Mountain::Track::FrontendCommand: frontend command dispatch
//!
//! ## What this is
//!
//! Frontend command dispatch; callers spell
//! `Track::FrontendCommand::DispatchFrontendCommand::DispatchFrontendCommand`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the child owns dispatch.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Frontend command dispatcher.
pub mod DispatchFrontendCommand;
