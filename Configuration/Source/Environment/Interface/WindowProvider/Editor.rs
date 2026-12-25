//! # LibraryMountain::Environment::Interface::WindowProvider::Editor: editor leaves
//!
//! ## Contract
//!
//! - Declares the `Editor` leaves: `EditorFromStored`, `StoredEditors`,
//!   `TabFromStored`, `TabFromEditor`, `BuildTabGroups`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one item.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// EditorFromStored.
pub mod EditorFromStored;

/// StoredEditors.
pub mod StoredEditors;

/// TabFromStored.
pub mod TabFromStored;

/// TabFromEditor.
pub mod TabFromEditor;

/// BuildTabGroups.
pub mod BuildTabGroups;
