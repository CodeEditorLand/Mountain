//! # LibraryMountain::RPC::CocoonService::GenericNotification::SkyEmit: sky-emit notifications
//!
//! ## Contract
//!
//! - Declares the sixteen sky-emit handler modules: `DisposeStatusBarItem`,
//!   `OnDidReceiveMessage`, `OpenExternal`, `OutputAppend`, `OutputAppendLine`,
//!   `OutputClear`, `OutputCreate`, `OutputDispose`, `OutputShow`,
//!   `ProgressComplete`, `ProgressStart`, `ProgressUpdate`,
//!   `SetLanguageConfiguration`, `SetStatusBarText`, `WebviewDispose` and
//!   `WebviewPostMessage`.
//! - `MUST` keep one notification handler per module so each channel is an
//!   independent atom.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each emit and
//!   any state update.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Emits `sky://statusbar/dispose` with the item id.
pub mod DisposeStatusBarItem;

/// Emits `sky://webview/postMessage` with the panel handle and message.
pub mod OnDidReceiveMessage;

/// Emits `sky://native/openExternal` with the URL.
pub mod OpenExternal;

/// Records and coalesces an output append on `sky://output/append`.
pub mod OutputAppend;

/// Records and emits one complete output line on `sky://output/append`.
pub mod OutputAppendLine;

/// Clears a stored output channel and emits `sky://output/clear`.
pub mod OutputClear;

/// Registers an output channel and emits `sky://output/create`.
pub mod OutputCreate;

/// Removes a stored output channel and emits `sky://output/dispose`.
pub mod OutputDispose;

/// Marks an output channel visible and emits `sky://output/show`.
pub mod OutputShow;

/// Emits `sky://progress/complete` with the report id.
pub mod ProgressComplete;

/// Emits `sky://progress/start` with id, title, location and cancellable.
pub mod ProgressStart;

/// Emits `sky://progress/update` with id, message and increment.
pub mod ProgressUpdate;

/// Emits `sky://language/configure` with the parameters verbatim.
pub mod SetLanguageConfiguration;

/// Emits `sky://statusbar/update` with the item id and text.
pub mod SetStatusBarText;

/// Emits `sky://webview/dispose` with the panel id.
pub mod WebviewDispose;

/// Emits `sky://webview/message` with the panel id, method and params.
pub mod WebviewPostMessage;
