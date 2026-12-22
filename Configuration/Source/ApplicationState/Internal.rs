//! # LibraryMountain::ApplicationState::Internal: internal state utilities
//!
//! ## Contract
//!
//! - `MUST` declare the utility child modules: `ExtensionScanner`,
//!   `PathResolution`, `Persistence`, `Recovery`, `Serialization` and
//!   `TextProcessing`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own each
//!   utility.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Extension directory scanning and cache management.
pub mod ExtensionScanner;

/// Memento storage path resolution.
pub mod PathResolution;

/// State persistence: memento loading and saving.
pub mod Persistence;

/// State recovery and validation after corruption.
pub mod Recovery;

/// URL-based serialization and deserialization.
pub mod Serialization;

/// Text line and end-of-line analysis.
pub mod TextProcessing;
