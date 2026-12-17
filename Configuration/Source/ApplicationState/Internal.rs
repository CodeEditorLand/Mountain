//! # Mountain::ApplicationState::Internal: private state utilities
//!
//! ## What this is
//!
//! Private utilities for `ApplicationState`: `ExtensionScanner` (scanning and
//! cache), `PathResolution` (memento paths), `Persistence` (memento load/save),
//! `Recovery` (validation after corruption), `Serialization` (URL-based
//! encode/decode) and `TextProcessing` (line/EOL analysis).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   utility.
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
