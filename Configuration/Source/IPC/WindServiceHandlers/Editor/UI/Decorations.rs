//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Decorations: decoration handlers
//!
//! ## Contract
//!
//! - `MUST` declare the decoration handlers: `DecorationsClear`,
//!   `DecorationsGet`, `DecorationsGetMany` and `DecorationsSet`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod DecorationsClear;

pub mod DecorationsGet;

pub mod DecorationsGetMany;

pub mod DecorationsSet;
