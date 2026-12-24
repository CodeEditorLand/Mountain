//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Textfile: Textfile handlers
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one handler.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Textfile/TextfileRead.rs"]
pub mod TextfileRead;

#[path = "Textfile/TextfileSave.rs"]
pub mod TextfileSave;

#[path = "Textfile/TextfileWrite.rs"]
pub mod TextfileWrite;
