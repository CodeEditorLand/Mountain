//! User-interface request state. Holds pending sync UI interactions
//! (dialogs/prompts) keyed by request ID. Single child file owns the struct;
//! callers spell `UIState::UIState::State`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Pending UI interaction state container.
pub mod UIState;
