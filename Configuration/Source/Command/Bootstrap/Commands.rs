//! # LibraryMountain::Command::Bootstrap::Commands: native command handlers
//!
//! ## Contract
//!
//! - Declares the native command handlers: `CommandHelloWorld`,
//!   `CommandOpenFile`, `CommandFormatDocument`, `CommandSaveDocument`,
//!   `CommandSetContext`, `CommandReloadWindow`, `VSCodeOpen` (the
//!   `vscode.open` command and its scheme/column helpers) and
//!   `PickWorkspaceFolder` (the `_workbench.pickWorkspaceFolder` picker and its
//!   option/parent helpers).
//! - Each handler is a `Pin<Box<dyn Future<Output = Result<Value, String>> +
//!   Send>>` over the application handle, window, runtime and JSON argument.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Logs a greeting and returns it.
pub mod CommandHelloWorld;

/// Opens the "Open File" dialog flow.
pub mod CommandOpenFile;

/// Formats the active document through the language-feature registry.
pub mod CommandFormatDocument;

/// Saves the active document through Sky's save request.
pub mod CommandSaveDocument;

/// Relays VS Code's built-in `setContext` command to the workbench.
pub mod CommandSetContext;

/// Reloads the webview window.
pub mod CommandReloadWindow;

/// VS Code's built-in `vscode.open` command and its scheme/column helpers.
pub mod VSCodeOpen;

/// Native `_workbench.pickWorkspaceFolder` quick-pick picker and helpers.
pub mod PickWorkspaceFolder;
