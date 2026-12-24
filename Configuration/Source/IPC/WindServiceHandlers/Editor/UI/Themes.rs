//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Themes: theme UI handlers
//!
//! ## Contract
//!
//! - `MUST` declare the theme UI handlers: `ThemesGetActive`, `ThemesList` and
//!   `ThemesSet`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Themes/ThemesGetActive.rs"]
pub mod ThemesGetActive;

#[path = "Themes/ThemesList.rs"]
pub mod ThemesList;

#[path = "Themes/ThemesSet.rs"]
pub mod ThemesSet;
