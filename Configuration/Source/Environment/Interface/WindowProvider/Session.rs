//! # LibraryMountain::Environment::Interface::WindowProvider::Session: session leaves
//!
//! ## Contract
//!
//! - Declares the `Session` leaves: `NowMillis`, `UnknownSession`, `URIText`,
//!   `ParseURI`, `TextField`, `IdentifierList`, `MergeSessionOptions`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one item.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// NowMillis.
pub mod NowMillis;

/// UnknownSession.
pub mod UnknownSession;

/// URIText.
pub mod URIText;

/// ParseURI.
pub mod ParseURI;

/// TextField.
pub mod TextField;

/// IdentifierList.
pub mod IdentifierList;

/// MergeSessionOptions.
pub mod MergeSessionOptions;
