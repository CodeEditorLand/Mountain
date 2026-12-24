//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::OpenAuxiliaryWindow: opens an auxiliary window
//!
//! ## Contract
//!
//! - `Fn::Fn(ApplicationHandle) -> Result<Value, String>`: builds a Tauri
//!   window over the `main` window's URL under a fresh `aux-<n>` label and
//!   returns the label as a JSON string.
//! - `MUST` allocate each label from the monotonic `NextAux::Const` counter so
//!   a closed window's label is never reused (mechanism:
//!   `AtomicU64::fetch_add`).
//! - Refuses a missing `main` window, an unreadable main URL or a window build
//!   failure when `Err` carries the step-prefixed message (mechanism: `Result`,
//!   `ok_or_else` and `map_err`).
//!
//! ## Limits
//!
//! - Does not decide whether the window shows a detached editor group or an
//!   auxiliary view; the new window's URL is the main window's URL unchanged.
//! - Does not keep a handle to the new window or retry a failed build.
//!
//! Implementation detail: `NextAux::Const` is read only by `Fn::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "OpenAuxiliaryWindow/NextAux.rs"]
pub mod NextAux;

#[path = "OpenAuxiliaryWindow/Fn.rs"]
pub mod Fn;
