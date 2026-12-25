//! # LibraryMountain::ApplicationState::State::FeatureState::Editor: editor feature state
//!
//! ## Contract
//!
//! - Declares `Decorations`, `Documents`, `Keybindings`, `NavigationHistory`
//!   and `WorkingCopy`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each feature
//!   slice.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Decorations;

pub mod Documents;

pub mod Keybindings;

pub mod NavigationHistory;

pub mod WorkingCopy;
