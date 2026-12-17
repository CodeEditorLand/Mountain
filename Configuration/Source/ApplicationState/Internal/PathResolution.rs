//! # Mountain::ApplicationState::Internal::PathResolution: memento paths
//!
//! ## What this is
//!
//! Resolves filesystem paths for memento storage files with sanitization for
//! cross-platform safety; it declares `ResolveMementoStorageFilePath` and
//! holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Unsafe path components: sanitization rejects them in the child module.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Memento storage file path resolution.
pub mod ResolveMementoStorageFilePath;
