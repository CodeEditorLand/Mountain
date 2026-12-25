//! # LibraryMountain::Route::Dimension::Shell: who owns the window
//!
//! ## Contract
//!
//! - `Enum` lists the shell dimension values (`Tauri`, `Browser`, `Node`,
//!   `Electron`).
//! - `As_Str::Fn(Value)` returns the env spelling; `From_Str::Fn(Text)` parses
//!   it.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the enum and its
//!   spelling helpers.

pub mod As_Str;

pub mod Enum;

pub mod From_Str;
