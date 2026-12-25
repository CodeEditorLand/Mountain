//! # LibraryMountain::Route::Dimension::ExtensionHost: how the extension host is hosted
//!
//! ## Contract
//!
//! - `Enum` lists the extension-host dimension values (`ServerNode`,
//!   `CocoonNode`, `CocoonInProcess`, `GroveWASM`, `WebWorker`, `None`).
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
