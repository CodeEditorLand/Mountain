//! # LibraryMountain::Environment::Workspace::DocumentProvider::Notifications: model events
//!
//! ## Contract
//!
//! - `NotifyModelAdded(<Environment>, <DocumentStateDTO>)`: sends
//!   `$acceptModelAdded` to `cocoon-main`.
//! - `NotifyModelChanged(<Environment>, <URI>, <NewVersion>, <Changes>,
//!   <IsDirty>, <IsUndoing>, <IsRedoing>)`: sends `$acceptModelChanged` with
//!   `versionId`, `changes`, `isDirty`, `isUndoing` and `isRedoing`.
//! - `NotifyModelSaved(<Environment>, <URI>)`: sends `$acceptModelSaved`.
//! - `NotifyModelRemoved(<Environment>, <URI>)`: sends `$acceptModelRemoved`.
//! - `NotifyModelLanguageChanged(<Environment>, <URI>, <LanguageId>)`: sends
//!   `$acceptModelLanguageChanged` with `[uriComponents, languageId]`.
//! - `NotifyDirtyStateChanged(<Environment>, <URI>, <IsDirty>)`: sends
//!   `$acceptDirtyStateChanged` with `[uriComponents, isDirty]`.
//! - `NotifyReadonlyStateChanged(<Environment>, <URI>, <IsReadonly>)`: sends
//!   `$acceptReadonlyStateChanged` with `[uriComponents, isReadonly]`.
//! - `NotifyEncodingChanged(<Environment>, <URI>, <Encoding>)`: sends
//!   `$acceptEncodingChanged` with `[uriComponents, encoding]`.
//! - `NotifyModelContentReplaced(<Environment>, <URI>, <Version>, <Content>,
//!   <IsDirty>)`: sends a full-content `$acceptModelChanged` event with `{
//!   changes: [], content, isDirty, versionId }`.
//! - `MUST` use `{external, $mid: 1}` URI components for changed, saved,
//!   removed and metadata notifications.
//!
//! ## Limits
//!
//! - Fire-and-forget: send failures are logged and never propagated.
//!
//! Cohesive mechanism: NotifyModelAdded, NotifyModelChanged, NotifyModelSaved,
//! NotifyModelRemoved and the metadata senders share the Cocoon document-model
//! notification shape.
//!
//! ## Categories
//!
//! - `Lifecycle` groups model lifecycle notifications and the model-changed
//!   event body: `NotifyModelAdded`, `ModelChangedEventData`,
//!   `NotifyModelChanged`, `NotifyModelSaved`, `NotifyModelRemoved` and
//!   `NotifyModelContentReplaced`.
//! - `Metadata` groups the shared metadata sender and metadata notifications:
//!   `SendDocumentMetadata`, `NotifyModelLanguageChanged`,
//!   `NotifyDirtyStateChanged`, `NotifyReadonlyStateChanged` and
//!   `NotifyEncodingChanged`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Notifications::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Lifecycle;

pub mod Metadata;

pub use Lifecycle::*;

pub use Metadata::*;
