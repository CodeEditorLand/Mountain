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
pub mod ProviderHandleOf;

/// Provider id reader.
pub mod ProviderIDOf;

/// Contributing extension id reader.
pub mod ExtensionIDOf;
