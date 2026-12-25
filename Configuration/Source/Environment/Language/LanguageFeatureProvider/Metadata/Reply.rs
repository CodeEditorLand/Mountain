//! # Reply: reply leaves
//!
//! ## Contract
//!
//! - Declares the `Reply` leaves: `NormalizeSemanticTokenReply`,
//!   `RemapTokenData`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one item.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// NormalizeSemanticTokenReply.
pub mod NormalizeSemanticTokenReply;

/// RemapTokenData.
pub mod RemapTokenData;
