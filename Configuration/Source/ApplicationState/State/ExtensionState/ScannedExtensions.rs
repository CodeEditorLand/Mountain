//! # Mountain::ApplicationState::State::ExtensionState::ScannedExtensions
//!
//! ## What this is
//!
//! Discovered-extension manifest state; callers spell
//! `ScannedExtensions::ScannedExtensions::Catalogue`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the child owns the
//!   catalogue.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Scanned extensions catalogue.
pub mod ScannedExtensions;
