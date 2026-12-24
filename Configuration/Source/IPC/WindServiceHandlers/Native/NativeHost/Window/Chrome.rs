//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome: window chrome handlers
//!
//! ## Contract
//!
//! - `MUST` declare the window chrome handlers: `CloseWindow`, `FocusWindow`,
//!   `GetWindows`, `OnDidChangeMaximizeState`, `OpenAuxiliaryWindow`,
//!   `SetDocumentEdited`, `SetRepresentedFilename`, `SetTitle`,
//!   `SetWindowAlwaysOnTop`, `ToggleWindowAlwaysOnTop` and `WindowExtras`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! ## Categories
//!
//! - `Controls` groups the window control handlers: `CloseWindow`,
//!   `FocusWindow`, `GetWindows`, `OnDidChangeMaximizeState`,
//!   `SetDocumentEdited`, `SetRepresentedFilename` and `SetTitle`.
//! - `Extras` groups auxiliary, always-on-top and extra window handlers:
//!   `OpenAuxiliaryWindow`, `SetWindowAlwaysOnTop`,
//!   `ToggleWindowAlwaysOnTop` and `WindowExtras`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Chrome::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Controls;

pub mod Extras;

pub use Controls::*;

pub use Extras::*;
