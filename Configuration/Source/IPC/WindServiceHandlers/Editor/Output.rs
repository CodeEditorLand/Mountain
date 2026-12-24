//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Output: output channel handlers
//!
//! ## Contract
//!
//! - Declares the output channel handlers `OutputAppend`, `OutputAppendLine`,
//!   `OutputClear`, `OutputCreate`, `OutputDispose`, `OutputReplace`,
//!   `OutputShow` and the `OutputRouter` dispatcher.
//! - The handler atoms emit `sky://output/*` Tauri events for the renderer to
//!   mount, mutate or focus the channel panel; `OutputRouter` owns dispatch.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its event.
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
