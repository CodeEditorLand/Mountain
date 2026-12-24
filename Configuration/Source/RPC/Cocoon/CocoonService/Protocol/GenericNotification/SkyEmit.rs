//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit: sky-emit notifications
//!
//! ## Contract
//!
//! - Declares six category routers over the thirty-one sky-emit handler
//!   modules: `Output` (`OutputAppend`, `OutputAppendLine`, `OutputClear`,
//!   `OutputCreate`, `OutputDispose`, `OutputHide`, `OutputReplace`,
//!   `OutputShow`), `Progress` (`ProgressComplete`, `ProgressEnd`,
//!   `ProgressReport`, `ProgressStart`, `ProgressUpdate`), `StatusBar`
//!   (`DisposeStatusBarItem`, `SetStatusBarText`, `StatusBarLifecycle`,
//!   `StatusBarMessage`), `Webview` (`OnDidReceiveMessage`, `WebviewDispose`,
//!   `WebviewLifecycle`, `WebviewPostMessage`), `Lifecycle` (`DebugLifecycle`,
//!   `TaskCompleted`, `TestsLifecycle`, `TreeRefresh`) and `Notification`
//!   (`LanguageServerStatus`, `MarkersChange`, `OpenExternal`,
//!   `SecurityIncident`, `SetLanguageConfiguration`, `WindowShowMessage`).
//! - Re-exports each category so `SkyEmit::<Name>` keeps naming every handler
//!   module directly.
//! - `MUST` keep one notification handler per module so each channel is an
//!   independent atom.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the category routers declare the
//!   children and the children own each emit and any state update.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Output-channel sky emits.
pub mod Output;

/// Progress-report sky emits.
pub mod Progress;

/// Status-bar sky emits.
pub mod StatusBar;

/// Webview sky emits.
pub mod Webview;

/// Debug, task, tests and tree-view lifecycle sky emits.
pub mod Lifecycle;

/// Language, diagnostics, external-open, security and notification sky emits.
pub mod Notification;

pub use Output::*;

pub use Progress::*;

pub use StatusBar::*;

pub use Webview::*;

pub use Lifecycle::*;

pub use Notification::*;
