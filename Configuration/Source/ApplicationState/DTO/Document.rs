//! # LibraryMountain::ApplicationState::DTO::Document: document state DTOs
//!
//! ## Contract
//!
//! - Declares `CustomDocumentStateDTO`, `DocumentStateDTO`,
//!   `RPCModelContentChangeDTO` and `RPCRangeDTO`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each DTO.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CustomDocumentStateDTO;

pub mod DocumentStateDTO;

pub mod RPCModelContentChangeDTO;

pub mod RPCRangeDTO;
