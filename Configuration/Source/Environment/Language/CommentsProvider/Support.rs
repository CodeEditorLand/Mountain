//! # LibraryMountain::Environment::Language::CommentsProvider::Support: support leaves
//!
//! ## Contract
//!
//! - Declares the `Support` leaves: `NowMillis`, `Invalid`, `URIText`,
//!   `RuntimeOf`, `ThreadKeyForHandle`, `ControllerOfKey`, `ThreadFromStored`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one item.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// NowMillis.
pub mod NowMillis;

/// Invalid.
pub mod Invalid;

/// URIText.
pub mod URIText;

/// RuntimeOf.
pub mod RuntimeOf;

/// ThreadKeyForHandle.
pub mod ThreadKeyForHandle;

/// ControllerOfKey.
pub mod ControllerOfKey;

/// ThreadFromStored.
pub mod ThreadFromStored;
