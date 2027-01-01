//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::RequestIdentifierCounter: request id counter
//!
//! ## Contract
//!
//! - `Const`: monotonic counter behind `NextRequestIdentifier::Fn`.
//!
//! ## Limits
//!
//! - Process-local only; starts at 1.

/// Monotonic counter behind `NextRequestIdentifier`.
pub(crate) static Const: AtomicU64 = AtomicU64::new(1);

use std::sync::atomic::AtomicU64;
