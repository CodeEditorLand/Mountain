//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Terminal::Provider: terminal provider identity helpers
//!
//! ## Contract
//!
//! - Declares `ProviderHandleOf`, `ProviderIDOf` and `ExtensionIDOf`: the
//!   provider handle/id and contributing extension id readers shared by the
//!   terminal provider registration and callback arms.
//!
//! ## Limits
//!
//! - This router holds no logic; the leaves own the parsing and hashing.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Stable provider handle.
#[path = "Provider/ProviderHandleOf.rs"]
pub mod ProviderHandleOf;

/// Provider id reader.
#[path = "Provider/ProviderIDOf.rs"]
pub mod ProviderIDOf;

/// Contributing extension id reader.
#[path = "Provider/ExtensionIDOf.rs"]
pub mod ExtensionIDOf;
