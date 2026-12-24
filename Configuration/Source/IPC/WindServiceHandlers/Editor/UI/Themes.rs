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

pub mod ThemesGetActive;

pub mod ThemesList;

pub mod ThemesSet;
