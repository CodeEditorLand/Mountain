//! # LibraryMountain::RPC::Cocoon::CocoonService::Window: window handlers
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. `CreateStatusBarItem`,
//!   `CreateWebviewPanel`, `DisposeWebviewPanel`, `OnDidReceiveMessage`,
//!   `OpenExternal`, `PostWebviewMessage`, `ReportProgress`,
//!   `SetStatusBarText`, `SetWebviewHTML`, `ShowErrorMessage`,
//!   `ShowInformationMessage`, `ShowProgress`, `ShowTextDocument` and
//!   `ShowWarningMessage` are retained because checked-in tests and generated
//!   tables name their files (VSCodeAPI `EVIDENCE` rows for the message
//!   handlers and `EditorBridge.test.ts` for `ShowTextDocument`); their `//! ##
//!   Legacy` header keeps them out of `SkyChannels.ts` `EmittedFrom`;
//!   `ShowInputBox` and `ShowQuickPick` were removed with the other unreachable
//!   typed handlers.
//!
//! ## Contract
//!
//! - Declares five category routers over the fourteen window-domain handler
//!   modules: `Webview` (`CreateWebviewPanel`, `DisposeWebviewPanel`,
//!   `OnDidReceiveMessage`, `PostWebviewMessage`, `SetWebviewHTML`), `Message`
//!   (`ShowErrorMessage`, `ShowInformationMessage`, `ShowWarningMessage`,
//!   `OpenExternal`), `StatusBar` (`CreateStatusBarItem`, `SetStatusBarText`),
//!   `Progress` (`ReportProgress`, `ShowProgress`) and `Document`
//!   (`ShowTextDocument`).
//! - Re-exports each category so `Window::<Name>` keeps naming every handler
//!   module directly.
//! - `MUST` expose each handler only through its child module (mechanism: `pub
//!   mod` declarations).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the category routers declare the
//!   children and the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Webview panel and message handlers.
pub mod Webview;

/// Message dialog and external-open handlers.
pub mod Message;

/// Status-bar item handlers.
pub mod StatusBar;

/// Progress indicator handlers.
pub mod Progress;

/// Text-document handler.
pub mod Document;

pub use Webview::*;

pub use Message::*;

pub use StatusBar::*;

pub use Progress::*;

pub use Document::*;
