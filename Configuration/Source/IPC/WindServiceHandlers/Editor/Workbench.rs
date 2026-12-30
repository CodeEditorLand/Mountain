//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Workbench: workbench editor channel categories
//!
//! Router for the workbench editor handler categories; each child owns one
//! handler category.

#[path = "Configuration.rs"]
pub mod Configuration;

#[path = "Model.rs"]
pub mod Model;

#[path = "Output.rs"]
pub mod Output;

#[path = "Secrets.rs"]
pub mod Secrets;

#[path = "Storage.rs"]
pub mod Storage;

#[path = "UI.rs"]
pub mod UI;

#[path = "Webview.rs"]
pub mod Webview;
