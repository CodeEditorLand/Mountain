//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Webview::Flags: process-local webview flags
//!
//! Router for the process-local flags and their accessors; each child owns one
//! flag or accessor.

#[path = "Ignore_Menu_Shortcuts_Flag.rs"]
pub mod Ignore_Menu_Shortcuts_Flag;

#[path = "Context_Menu_Visible_Flag.rs"]
pub mod Context_Menu_Visible_Flag;

#[path = "Reference_State.rs"]
pub mod Reference_State;

#[path = "Ignore_Menu_Shortcuts.rs"]
pub mod Ignore_Menu_Shortcuts;

#[path = "Context_Menu_Visible.rs"]
pub mod Context_Menu_Visible;

#[path = "Reference.rs"]
pub mod Reference;
