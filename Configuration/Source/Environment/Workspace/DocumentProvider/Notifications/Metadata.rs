//! # LibraryMountain::Environment::Workspace::DocumentProvider::Notifications::Metadata: document metadata events
//!
//! Router for the shared metadata sender and metadata notifications; each
//! child owns one leaf.

/// SendDocumentMetadata.
#[path = "SendDocumentMetadata.rs"]
pub mod SendDocumentMetadata;

/// NotifyModelLanguageChanged.
#[path = "NotifyModelLanguageChanged.rs"]
pub mod NotifyModelLanguageChanged;

/// NotifyDirtyStateChanged.
#[path = "NotifyDirtyStateChanged.rs"]
pub mod NotifyDirtyStateChanged;

/// NotifyReadonlyStateChanged.
#[path = "NotifyReadonlyStateChanged.rs"]
pub mod NotifyReadonlyStateChanged;

/// NotifyEncodingChanged.
#[path = "NotifyEncodingChanged.rs"]
pub mod NotifyEncodingChanged;
