//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Document: Document handlers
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

pub mod ModelClose;

pub mod ModelGet;

pub mod ModelGetAll;

pub mod ModelOpen;

pub mod ModelRevert;

pub mod ModelSetEncoding;

pub mod ModelSetReadonly;

pub mod ModelUpdateContent;
