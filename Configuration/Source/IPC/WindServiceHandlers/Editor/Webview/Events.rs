//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Webview::Events: forwarded webview events
//!
//! Router for the forwarded event constants and event builder; each child owns
//! one leaf.

#[path = "FindInFrame_Event.rs"]
pub mod FindInFrame_Event;

#[path = "StopFindInFrame_Event.rs"]
pub mod StopFindInFrame_Event;

#[path = "Event_Of.rs"]
pub mod Event_Of;
