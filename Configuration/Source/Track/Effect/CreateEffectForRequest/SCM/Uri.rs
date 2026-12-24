//! # CreateEffectForRequest::SCM::Uri: SCM URI helpers
//!
//! ## Contract
//!
//! - `RootURIString::Fn(&Value) -> String`: rebuilds a URL string from a
//!   VS Code URI payload JSON object, a bare string, or an
//!   `{ external }` / `{ path }` object; falls back to `file:///`.
//!
//! ## Limits
//!
//! - Falls back to `file:///` for an empty or unrecognized value.

/// SCM root URI string builder.
#[path = "Uri/RootURIString.rs"]
pub mod RootURIString;
