//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures::Position: language-feature positions
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one position
//!   shape.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each shape.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod PositionFrom;

pub mod PositionOf;

pub mod PositionsOf;

pub mod WirePosition;
