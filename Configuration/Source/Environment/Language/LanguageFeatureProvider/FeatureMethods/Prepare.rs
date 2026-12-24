//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Prepare: prepare operations
//!
//! ## Contract
//!
//! - Declares the prepare operations: `PrepareCallHierarchy`, `PrepareDocumentPaste`, `PrepareRename`, `PrepareTypeHierarchy`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation.
//!
//! Schema index: this file declares its children and holds no definition of its own.

/// PrepareCallHierarchy.
pub mod PrepareCallHierarchy;

/// PrepareDocumentPaste.
pub mod PrepareDocumentPaste;

/// PrepareRename.
pub mod PrepareRename;

/// PrepareTypeHierarchy.
pub mod PrepareTypeHierarchy;
