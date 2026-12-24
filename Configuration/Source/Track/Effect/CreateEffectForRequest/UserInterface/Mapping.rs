//! # LibraryMountain::Track::Effect::CreateEffectForRequest::UserInterface::Mapping: value-to-DTO mapping helpers
//!
//! ## Contract
//!
//! - Declares `SeverityOf`.
//!
//! ## Limits
//!
//! - This router holds no logic; the leaf owns the severity mapping.

/// Severity value mapper.
#[path = "Mapping/SeverityOf.rs"]
pub mod SeverityOf;
