//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Prepare: prepare operations
//!
//! ## Contract
//!
//! - Declares the prepare operations: `PrepareCallHierarchy`,
//!   `PrepareDocumentPaste`, `PrepareRename`, `PrepareTypeHierarchy`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// PrepareCallHierarchy.
#[path = "Prepare/PrepareCallHierarchy.rs"]
pub mod PrepareCallHierarchy;

/// PrepareDocumentPaste.
#[path = "Prepare/PrepareDocumentPaste.rs"]
pub mod PrepareDocumentPaste;

/// PrepareRename.
#[path = "Prepare/PrepareRename.rs"]
pub mod PrepareRename;

/// PrepareTypeHierarchy.
#[path = "Prepare/PrepareTypeHierarchy.rs"]
pub mod PrepareTypeHierarchy;
