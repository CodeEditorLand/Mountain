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

#[path = "Decorations/DecorationsClear.rs"]
pub mod DecorationsClear;

#[path = "Decorations/DecorationsGet.rs"]
pub mod DecorationsGet;

#[path = "Decorations/DecorationsGetMany.rs"]
pub mod DecorationsGetMany;

#[path = "Decorations/DecorationsSet.rs"]
pub mod DecorationsSet;
