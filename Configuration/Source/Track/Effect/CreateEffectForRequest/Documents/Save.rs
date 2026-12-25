//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Documents::Save: document save helper
//!
//! ## Contract
//!
//! - `SaveDocumentAt::Fn(&Arc<ApplicationRunTime>, URL) -> Result<Value,
//!   String>`: saves the document at `URI` through the document provider,
//!   resolving to the provider's boolean JSON result or its error string.
//!
//! ## Limits
//!
//! - Does not resolve or create target documents; the provider owns saving.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Document provider save helper.
#[path = "Save/SaveDocumentAt.rs"]
pub mod SaveDocumentAt;
