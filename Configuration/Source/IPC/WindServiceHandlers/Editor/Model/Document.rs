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

#[path = "Document/ModelClose.rs"]
pub mod ModelClose;

#[path = "Document/ModelGet.rs"]
pub mod ModelGet;

#[path = "Document/ModelGetAll.rs"]
pub mod ModelGetAll;

#[path = "Document/ModelOpen.rs"]
pub mod ModelOpen;

#[path = "Document/ModelRevert.rs"]
pub mod ModelRevert;

#[path = "Document/ModelSetEncoding.rs"]
pub mod ModelSetEncoding;

#[path = "Document/ModelSetReadonly.rs"]
pub mod ModelSetReadonly;

#[path = "Document/ModelUpdateContent.rs"]
pub mod ModelUpdateContent;
