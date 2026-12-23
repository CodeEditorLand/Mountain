//! # LibraryMountain::RPC::CocoonService::Window: window handlers
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only
//!   those, so no live path calls this module. Retained as legacy reference
//!   until removal; any `sky://` emit in it remains listed in
//!   `SkyChannels.ts` `EmittedFrom` because that provenance is a syntactic
//!   scan.
//!
//! ## Contract
//!
//! - Declares the sixteen window-domain handler modules: `CreateStatusBarItem`,
//!   `CreateWebviewPanel`, `DisposeWebviewPanel`, `OnDidReceiveMessage`,
//!   `OpenExternal`, `PostWebviewMessage`, `ReportProgress`,
//!   `SetStatusBarText`, `SetWebviewHTML`, `ShowErrorMessage`,
//!   `ShowInformationMessage`, `ShowInputBox`, `ShowProgress`, `ShowQuickPick`,
//!   `ShowTextDocument` and `ShowWarningMessage`.
//! - `MUST` expose each handler only through its child module (mechanism: `pub
//!   mod` declarations).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// CreateStatusBarItem handler: creates a status-bar item for an extension.
pub mod CreateStatusBarItem;

/// CreateWebviewPanel handler: creates a new webview panel.
pub mod CreateWebviewPanel;

/// DisposeWebviewPanel handler: disposes an existing webview panel.
pub mod DisposeWebviewPanel;

/// OnDidReceiveMessage handler: processes a message received from a webview.
pub mod OnDidReceiveMessage;

/// OpenExternal handler: opens a URI in an external application.
pub mod OpenExternal;

/// PostWebviewMessage handler: posts a message to a webview panel.
pub mod PostWebviewMessage;

/// ReportProgress handler: reports progress on a long-running operation.
pub mod ReportProgress;

/// SetStatusBarText handler: updates the text of a status-bar item.
pub mod SetStatusBarText;

/// SetWebviewHTML handler: sets the HTML content of a webview panel.
pub mod SetWebviewHTML;

/// ShowErrorMessage handler: displays an error message dialog to the user.
pub mod ShowErrorMessage;

/// ShowInformationMessage handler: displays an informational message dialog.
pub mod ShowInformationMessage;

/// ShowInputBox handler: prompts the user for text input.
pub mod ShowInputBox;

/// ShowProgress handler: displays a progress indicator in the UI.
pub mod ShowProgress;

/// ShowQuickPick handler: presents a quick-pick selection list to the user.
pub mod ShowQuickPick;

/// ShowTextDocument handler: opens and reveals a text document in the editor.
pub mod ShowTextDocument;

/// ShowWarningMessage handler: displays a warning message dialog to the user.
pub mod ShowWarningMessage;
