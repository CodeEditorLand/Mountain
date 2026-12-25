//! # LibraryMountain::Environment::Interface::WindowProvider::Convert: convert leaves
//!
//! ## Contract
//!
//! - Declares the `Convert` leaves: `ValidateAgainst`, `BrowserTabFromStored`,
//!   `TerminalToValue`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one item.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// ValidateAgainst.
pub mod ValidateAgainst;

/// BrowserTabFromStored.
pub mod BrowserTabFromStored;

/// TerminalToValue.
pub mod TerminalToValue;
