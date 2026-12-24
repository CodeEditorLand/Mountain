//! # LibraryMountain::Command::LanguageFeature::Support: shared language-feature helpers
//!
//! ## Contract
//!
//! - Declares `InvokeProvider` (provider invocation and JSON serialisation) and
//!   `Validation` (shared request validation).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Shared provider invocation and JSON serialisation helper.
pub mod InvokeProvider;

/// Shared request validation for the language-feature commands.
pub mod Validation;
