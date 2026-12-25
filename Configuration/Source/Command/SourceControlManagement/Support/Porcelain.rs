//! # LibraryMountain::Command::SourceControlManagement::Support::Porcelain: git porcelain path parsing
//!
//! ## Contract
//!
//! - `RenameTarget::Fn`: returns the new path of one porcelain path field, or
//!   the field itself when it is not a rename/copy pair.
//! - `ClosingQuote::Fn`: index of the closing `"` of a C-style quoted path,
//!   honouring backslash escapes.
//! - `Unquote::Fn`: unquotes one git C-style quoted path, decoding backslash
//!   escapes and octal byte sequences; an unquoted or malformed path is
//!   returned unchanged.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Finds the closing quote of a C-style quoted path.
pub mod ClosingQuote;

/// Returns the new path of a porcelain path field.
pub mod RenameTarget;

/// Unquotes one git C-style quoted path.
pub mod Unquote;
