//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Cocoon::NativeExtensionHostRPC: stock renderer ownership signal
//!
//! ## Contract
//!
//! - `Const`: `true` once Mountain relayed a renderer extension-host RPC frame
//!   (`cocoon:extensionHostMessage`) from Wind's native MessagePort relay to
//!   Cocoon. That relay exists only when Wind installed the Cocoon-backed
//!   extension-host port (`__LAND_EXTHOST_NATIVE_RPC__`), which is the single
//!   ownership signal that the stock renderer's `MainThread*` implementations
//!   (including `MainThreadTerminalService` and
//!   `MainThreadTerminalShellIntegration`) own the ext-host flows.
//! - `MarkActive()` is the single writer, called by the existing native
//!   extension-host relay handler (`ExtensionHostMessage::Fn`) when it forwards
//!   a renderer frame. `IsActive()` is the single reader used by
//!   `TerminalProvider` to suppress Mountain-origin terminal lifecycle and
//!   shell-integration Cocoon notifications that would duplicate the stock
//!   renderer's announcements; the non-native fallback (no native relay) keeps
//!   emitting them so Cocoon's reverse terminal mirror still records Mountain
//!   terminal ids.
//! - Never cleared: the native port is installed for the page lifetime.
//!
//! ## Limits
//!
//! - Process-wide atomic; a renderer page that never relays an ext-host frame
//!   (native port not installed) stays on the fallback path.
//! - Set on the first relayed frame; before that frame the fallback behavior
//!   applies.

/// Whether the stock renderer's native extension-host RPC relay is active.
pub(crate) static Const:AtomicBool = AtomicBool::new(false);

/// Marks the native extension-host RPC relay active.
pub(crate) fn MarkActive() {

	Const.store(true, Ordering::Relaxed);
}

/// Whether the native extension-host RPC relay has been observed.
pub(crate) fn IsActive() -> bool {

	Const.load(Ordering::Relaxed)
}

#[cfg(test)]
mod Test {
	use super::{IsActive, MarkActive};

	#[test]
	fn MarkActiveMakesTheStockRendererOwnershipSignalReadable() {
		MarkActive();

		assert!(IsActive());

		MarkActive();

		assert!(IsActive());
	}
}

use std::sync::atomic::{AtomicBool, Ordering};
