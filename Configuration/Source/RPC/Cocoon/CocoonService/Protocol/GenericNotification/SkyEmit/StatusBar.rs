//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::StatusBar: status-bar emits
//!
//! ## Contract
//!
//! - Declares the four status-bar sky-emit handler modules:
//!   `DisposeStatusBarItem`, `SetStatusBarText`, `StatusBarLifecycle` and
//!   `StatusBarMessage`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each emit.

/// Emits `sky://statusbar/dispose` with the item id.
pub mod DisposeStatusBarItem;

/// Emits `sky://statusbar/update` with the item id and text.
pub mod SetStatusBarText;

/// Emits `sky://statusbar/<suffix>` for `statusBar.update`/`dispose`.
pub mod StatusBarLifecycle;

/// Emits `sky://statusbar/set-message` with text and hide delay.
pub mod StatusBarMessage;
