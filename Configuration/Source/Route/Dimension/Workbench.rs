//! # LibraryMountain::Route::Dimension::Workbench: how the UI is obtained
//!
//! ## Contract
//!
//! - `Enum` lists the workbench dimension values (`Server`, `Static`,
//!   `Bundled`, `Sky`, `Embedded`, `RemoteWeb`, `Desktop`, `None`).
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
