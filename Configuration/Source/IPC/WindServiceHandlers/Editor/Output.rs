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

#[path = "Output/OutputAppend.rs"]
pub mod OutputAppend;

#[path = "Output/OutputAppendLine.rs"]
pub mod OutputAppendLine;

#[path = "Output/OutputClear.rs"]
pub mod OutputClear;

#[path = "Output/OutputCreate.rs"]
pub mod OutputCreate;

#[path = "Output/OutputDispose.rs"]
pub mod OutputDispose;

#[path = "Output/OutputReplace.rs"]
pub mod OutputReplace;

#[path = "Output/OutputShow.rs"]
pub mod OutputShow;

#[path = "Output/OutputRouter.rs"]
pub mod OutputRouter;
