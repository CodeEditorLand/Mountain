//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO::Support: private helpers
//!
//! ## Contract
//!
//! - Declares the private helper modules used by `DocumentStateDTO`:
//!   `MaxDocumentLines`, `MaxLineLength`, `MaxLanguageIDLength`,
//!   `ApplyDeltaChanges`, `ApplyLineLocalChanges`, `CharColumnToByteOffset`,
//!   `PositionToOffset` and `CMP_Range_Position`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

pub(super) mod MaxDocumentLines;

pub(super) mod MaxLineLength;

pub(super) mod MaxLanguageIDLength;

pub(super) mod ApplyDeltaChanges;

pub(super) mod ApplyLineLocalChanges;

pub(super) mod CharColumnToByteOffset;

pub(super) mod PositionToOffset;

pub(super) mod CMP_Range_Position;
