//! # Output channel handlers
//!
//! `vscode.window.createOutputChannel(...)` flows in from Cocoon
//! via gRPC; the WindServiceHandlers dispatcher (`mod.rs:648-663`)
//! invokes one of these five free functions which emit a
//! `sky://output/*` Tauri event for the renderer to mount /
//! mutate / focus the channel panel.
//!
//! Layout (one export per file, file name = identity):
//! - `OutputCreate::OutputCreate`
//! - `OutputAppend::OutputAppend`
//! - `OutputAppendLine::OutputAppendLine`
//! - `OutputClear::OutputClear`
//! - `OutputShow::OutputShow`
//!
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
