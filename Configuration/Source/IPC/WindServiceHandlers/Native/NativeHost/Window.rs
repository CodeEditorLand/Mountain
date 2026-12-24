//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window: window handler index
//!
//! ## Contract
//!
//! - `MUST` declare the window geometry handlers (`Geometry`) and the window
//!   chrome handlers (`Chrome`), all gated by
//!   `#[Rail::when("Capability/Window")]` where their declarations require it.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Window geometry: size, position, maximize and fullscreen state.
pub mod Geometry;

/// Window chrome: focus, visibility, title and always-on-top state.
pub mod Chrome;
