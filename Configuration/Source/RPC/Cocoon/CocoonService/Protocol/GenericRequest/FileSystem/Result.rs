//! # GenericRequest::FileSystem::Result: shared response builders
//!
//! ## Contract
//!
//! - Declares the two shared `GenericResponse` builder modules: `Ok` and `Err`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children build the response
//!   frames.

/// Builds a successful `GenericResponse`.
pub mod Ok;

/// Builds a failing `GenericResponse`.
pub mod Err;
