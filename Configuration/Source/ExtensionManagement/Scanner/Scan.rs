//! # LibraryMountain::ExtensionManagement::Scanner::Scan: directory scanning and classification
//!
//! ## Contract
//!
//! - Declares `Directory` (scan entry point and user-root classifier), `Policy`
//!   (test-only/deny directory predicates) and `Platform` (identifier and
//!   target-platform extraction).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each step.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Scan entry point and user-extension-root classifier.
pub mod Directory;

/// Test-only and deny-list directory predicates.
pub mod Policy;

/// Identifier and target-platform extraction.
pub mod Platform;
