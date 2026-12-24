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

pub mod TextfileRead;

pub mod TextfileSave;

pub mod TextfileWrite;
