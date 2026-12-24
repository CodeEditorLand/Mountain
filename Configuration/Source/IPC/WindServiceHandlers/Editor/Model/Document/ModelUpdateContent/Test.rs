//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Document::ModelUpdateContent::Test: model event tests
//!
//! Tests that prove the content-replace event reports the supplied dirty flag.
//!
//! Leaves: `ContentReplacedEventCarriesTheDocumentDirtyState`,
//! `ContentDeltaEventCarriesChangesWithoutContent`.

/// A content replace reports the supplied dirty flag rather than a literal.
#[path = "Test/ContentReplacedEventCarriesTheDocumentDirtyState.rs"]
mod ContentReplacedEventCarriesTheDocumentDirtyState;

/// A delta event carries the 1-based changes and omits full `content`.
#[path = "Test/ContentDeltaEventCarriesChangesWithoutContent.rs"]
mod ContentDeltaEventCarriesChangesWithoutContent;
