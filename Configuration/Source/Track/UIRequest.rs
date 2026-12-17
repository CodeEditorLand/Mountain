//! # Mountain::Track::UIRequest: UI request resolution
//!
//! ## What this is
//!
//! UI request resolution; the single Tauri command lives in
//! `ResolveUIRequest.rs` and callers spell
//! `Track::UIRequest::ResolveUIRequest::ResolveUIRequest`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the child owns
//!   resolution.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// UI request resolution handler.
pub mod ResolveUIRequest;
