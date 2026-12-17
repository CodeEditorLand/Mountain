//! # Mountain::Track::Effect::CreateEffectForRequest::Utilities
//!
//! ## What this is
//!
//! Shared utilities for `CreateEffectForRequest` domain handlers: parameter
//! parsing (`Params`) and proxy/redirect helpers (`Proxy`); it declares both
//! children and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   helpers.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Parameter parsing helpers.
pub mod Params;

/// Proxy (redirect) helpers.
pub mod Proxy;
