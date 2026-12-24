//! # LibraryMountain::ProcessManagement::ServerManagement::Discovery: serve-script discovery
//!
//! ## Contract
//!
//! - Declares the discovery helpers: `Candidates`, `ResolveServeScript`,
//!   `ResolveServeScriptStandalone` and `ServerServeProbe`.
//! - `MUST` keep each helper at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

/// Candidate `serve.js` paths in probe order.
pub mod Candidates;

/// Resolves `serve.js` with an `AppHandle`.
pub mod ResolveServeScript;

/// Resolves `serve.js` without an `AppHandle`.
pub mod ResolveServeScriptStandalone;

/// Bundled resource path to the server entry.
pub mod ServerServeProbe;
