//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Document::ModelUpdateContent: replace an open model's content
//!
//! ## Contract
//!
//! - `Fn::Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire
//!   method `model:updateContent`; replaces an open model's content, increments
//!   `Version`, recomputes `Lines`, sets `IsDirty = true`, notifies Cocoon
//!   `$acceptModelChanged` with `ContentReplacedEventData::Fn`, and returns
//!   `{ uri, content, version, languageId }`.
//! - `ContentReplacedEventData::Fn(<Content>, <Version>, <IsDirty>) -> Value`:
//!   builds the `$acceptModelChanged` body for a full-content replace.
//! - `ContentDeltaEventData::Fn(<Changes>, <Version>, <IsDirty>) -> Value`:
//!   builds the `$acceptModelChanged` body for an incremental delta (changes
//!   populated, no full `content`).
//! - Refuses a missing or non-string URI/content by returning
//!   `"model:updateContent requires ..."` and a model that is not open by
//!   returning `"model:updateContent - model not open: ..."` (mechanism:
//!   `M!`/`Require` and `Option`).
//!
//! ## Limits
//!
//! - Does not wait for the Cocoon notification and ignores its error.
//! - Always marks the stored document dirty; the dirty flag passed to Cocoon is
//!   the stored flag after that mutation.
//!
//! Test harness: `Test` proves the content-replace event reports the supplied
//! dirty flag and a delta event omits full content.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "ModelUpdateContent/ContentReplacedEventData.rs"]
pub mod ContentReplacedEventData;

#[path = "ModelUpdateContent/ContentDeltaEventData.rs"]
pub mod ContentDeltaEventData;

#[path = "ModelUpdateContent/Fn.rs"]
pub mod Fn;

#[cfg(test)]
#[path = "ModelUpdateContent/Test.rs"]
mod Test;
