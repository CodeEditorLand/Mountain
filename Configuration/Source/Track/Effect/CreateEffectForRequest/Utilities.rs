//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities: shared helpers
//!
//! ## Contract
//!
//! - Declares the `CreateEffectForRequest` helper children: `Params` and
//!   `Proxy`.
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Params` owns parameter
//!   extraction and `Proxy` owns the Cocoon proxy helper.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Parameter parsing helpers.
pub mod Params;

/// Proxy (redirect) helpers.
pub mod Proxy;
