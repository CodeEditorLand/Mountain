//! # Mountain::ApplicationState::State::FeatureState::Keybindings
//!
//! ## What this is
//!
//! Keybinding registration state; callers spell
//! `Keybindings::KeybindingState::{KeybindingEntry, KeybindingState}`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `KeybindingState` owns
//!   entries.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Keybinding state container.
pub mod KeybindingState;
