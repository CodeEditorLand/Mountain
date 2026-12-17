//! # Mountain::IPC::WindServiceHandlers::Output: output channel handlers
//!
//! ## What this is
//!
//! Output channel handlers: `vscode.window.createOutputChannel(...)` flows from
//! Cocoon via gRPC and the dispatcher invokes one of these atoms, each emitting
//! a `sky://output/*` Tauri event for the renderer to mount/mutate/focus the
//! channel panel; it declares `OutputAppend`, `OutputAppendLine`,
//! `OutputClear`, `OutputCreate`, `OutputDispose`, `OutputReplace`,
//! `OutputShow` and `OutputRouter`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own the
//!   events.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod OutputAppend;

pub mod OutputAppendLine;

pub mod OutputClear;

pub mod OutputCreate;

pub mod OutputDispose;

pub mod OutputReplace;

pub mod OutputShow;

pub mod OutputRouter;
