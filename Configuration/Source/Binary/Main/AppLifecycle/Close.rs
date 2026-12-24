//! # LibraryMountain::Binary::Main::AppLifecycle::Close: CloseRequested intercept
//!
//! ## Contract
//!
//! - `Intercept::Fn(MainWindow)`: installs the CloseRequested intercept,
//!   Destroyed lock cleanup and focus notification handler on the main window.
//! - `MUST` release extension locks only on `Destroyed`, never on the
//!   intercepted `CloseRequested`.
//! - `EncodedNativeHandle::Fn` and `ReleaseExtensionLocks::Fn` are the
//!   implementation helpers for the focus and Destroyed arms.
//!
//! ## Limits
//!
//! - Does not build the window or handle the webview's close reply; Sky calls
//!   `nativeHost:closeWindow` for the final teardown.
//! - Does not release extension locks on process exit (`Shutdown::Exit`).
//! - The native window handle is Windows-only; macOS/Linux send `null`.
//! - Only the main window's `Focused` event is tracked.
//!
//! Because: on macOS Tauri maps Cmd+W to NSWindow's `performClose:` and the
//! menu wins the responder chain, so the webview never sees the keydown.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Base64-encoded native window handle bytes for the window.
#[path = "Close/EncodedNativeHandle.rs"]
pub mod EncodedNativeHandle;

/// Releases every extension lock and waiter owned by the closing window.
#[path = "Close/ReleaseExtensionLocks.rs"]
pub mod ReleaseExtensionLocks;

/// Installs the CloseRequested intercept and Destroyed lock cleanup.
#[path = "Close/Intercept.rs"]
pub mod Intercept;
