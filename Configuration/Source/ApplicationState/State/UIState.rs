//! # Mountain::ApplicationState::State::UIState: pending UI interactions
//!
//! ## What this is
//!
//! User-interface request state holding pending synchronous UI interactions
//! (dialogs/prompts) keyed by request ID; callers spell
//! `UIState::UIState::State`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the child owns the
//!   struct.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Pending UI interaction state container.
pub mod UIState;
