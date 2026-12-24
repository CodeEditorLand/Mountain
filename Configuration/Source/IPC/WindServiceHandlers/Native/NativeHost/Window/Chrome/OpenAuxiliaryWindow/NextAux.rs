//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::OpenAuxiliaryWindow::NextAux: auxiliary window label counter
//!

use std::sync::atomic::AtomicU64;

/// Monotonic label suffix so a closed window's label is never reused.
pub(super) static Const:AtomicU64 = AtomicU64::new(1);
